import { sampleSessions, type SessionItem } from '@/features/chat/data'
import { MODELS } from '@/features/chat/options'
import { moveItem } from '@/shared/lib/moveItem'
import { createSlice, type PayloadAction } from '@reduxjs/toolkit'

type Permission = 'once' | 'always' | 'deny'

interface SessionState {
  list: SessionItem[]
  activeId: string
  permission: Permission | null
  openGroups: Record<string, boolean>
  composer: {
    text: string
    skill: string | null
    model: string
    reasoning: string
    agent: string
    permissionMode: string
  }
  running: boolean
  queued: string[]
}

const THINKING_TICKS = 26
const RUN_TICKS = 20
const SKILL_REPLY = 'I added this to `CHANGELOG.md`: "Click a todo to mark it as done."'
const REPLY = "I'll add a Clear button to `list.ts` that removes the finished todos and saves the rest."

const initialState: SessionState = {
  list: sampleSessions,
  activeId: 's1',
  permission: null,
  openGroups: { edit: true },
  composer: {
    text: '',
    skill: null,
    model: MODELS[0],
    reasoning: 'high',
    agent: 'Build',
    permissionMode: 'Ask first',
  },
  running: true,
  queued: ['Then let me delete a todo'],
}

const activeIn = (state: SessionState) => state.list.find(({ id }) => id === state.activeId)

function replyNextWord(session: SessionItem) {
  if (!session.log || !session.reply) return
  const [word, ...rest] = session.reply.split(' ')
  if (session.thinkingTicks === undefined) session.log[session.log.length - 1][1] += ` ${word}`
  else session.log.push(['agent', word])
  session.thinkingTicks = undefined
  session.reply = rest.join(' ')
  if (!rest.length) session.status = 'done'
}

export const sessionSlice = createSlice({
  name: 'session',
  initialState,
  reducers: {
    selectSession: (state, action: PayloadAction<string>) => {
      state.activeId = action.payload
    },
    newSession: (state) => {
      const empty = state.list.find((session) => session.empty)
      if (!empty)
        state.list.push({
          id: 'new',
          title: 'New session',
          branch: 'mark-done',
          age: 'now',
          status: 'idle',
          empty: true,
        })
      state.activeId = empty?.id ?? 'new'
    },
    send: (state, action: PayloadAction<string>) => {
      const session = activeIn(state)
      const text = action.payload.trim()
      if (!session?.empty || !text) return
      session.id = `chat-${state.list.length}`
      session.title = text
      session.empty = false
      session.status = 'running'
      session.log = [['you', text]]
      session.thinkingTicks = THINKING_TICKS
      session.reply = text.startsWith('/') ? SKILL_REPLY : REPLY
      state.activeId = session.id
    },
    tick: (state) => {
      for (const session of state.list) {
        if (session.status !== 'running') continue
        if (session.thinkingTicks) session.thinkingTicks -= 1
        else if (session.log) replyNextWord(session)
        else {
          session.status = 'done'
          state.running = false
        }
      }
    },
    answerPermission: (state, action: PayloadAction<Permission>) => {
      state.permission = action.payload
      const session = activeIn(state)
      if (session?.status !== 'waiting') return
      session.status = 'running'
      session.thinkingTicks = RUN_TICKS
    },
    toggleGroup: (state, action: PayloadAction<string>) => {
      state.openGroups[action.payload] = !state.openGroups[action.payload]
    },
    stop: (state) => {
      const session = activeIn(state)
      if (session) session.status = 'done'
      if (!session?.log) state.running = false
    },
    queue: (state, action: PayloadAction<string>) => {
      const text = action.payload.trim()
      if (!text) return
      const log = activeIn(state)?.log
      if (log) log.push(['you', text])
      else state.queued.push(text)
    },
    unqueue: (state, action: PayloadAction<number>) => {
      state.queued.splice(action.payload, 1)
    },
    setComposer: (state, action: PayloadAction<Partial<SessionState['composer']>>) => {
      Object.assign(state.composer, action.payload)
    },
    renameSession: (state, action: PayloadAction<{ id: string; title: string }>) => {
      const session = state.list.find(({ id }) => id === action.payload.id)
      const title = action.payload.title.trim()
      if (session && title) session.title = title
    },
    closeSession: (state, action: PayloadAction<string>) => {
      state.list = state.list.filter(({ id }) => id !== action.payload)
      if (state.activeId === action.payload) state.activeId = state.list[0]?.id ?? ''
    },
    moveSession: (state, action: PayloadAction<{ from: string; to: string }>) => {
      moveItem(state.list, action.payload)
    },
  },
})

export const sessionActions = sessionSlice.actions
