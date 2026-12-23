import { moveItem } from '@/shared/lib/moveItem'
import { createSlice, type PayloadAction } from '@reduxjs/toolkit'

export type SpecialTab = 'changes'

interface EditorTab {
  id: string
  kind: 'file' | SpecialTab
}

interface EditorState {
  tabs: EditorTab[]
  active: string | null
  history: string[]
  historyIndex: number
}

const FIRST_FILE = 'src/todos.ts'

const initialState: EditorState = {
  tabs: [{ id: FIRST_FILE, kind: 'file' }],
  active: FIRST_FILE,
  history: [FIRST_FILE],
  historyIndex: 0,
}

function open(state: EditorState, id: string) {
  if (state.active === id) return
  state.history = [...state.history.slice(0, state.historyIndex + 1), id]
  state.historyIndex = state.history.length - 1
  state.active = id
}

function openTab(state: EditorState, tab: EditorTab) {
  if (!state.tabs.some(({ id }) => id === tab.id)) state.tabs.push(tab)
  open(state, tab.id)
}

function step(state: EditorState, offset: number) {
  const id = state.history[state.historyIndex + offset]
  if (!id) return
  state.historyIndex += offset
  state.active = id
}

export const editorSlice = createSlice({
  name: 'editor',
  initialState,
  reducers: {
    openFile: (state, action: PayloadAction<string>) => openTab(state, { id: action.payload, kind: 'file' }),
    openSpecial: (state, action: PayloadAction<SpecialTab>) =>
      openTab(state, { id: action.payload, kind: action.payload }),
    activate: (state, action: PayloadAction<string>) => open(state, action.payload),
    back: (state) => step(state, -1),
    forward: (state) => step(state, 1),
    closeTab: (state, action: PayloadAction<string>) => {
      const index = state.tabs.findIndex(({ id }) => id === action.payload)
      state.tabs = state.tabs.filter(({ id }) => id !== action.payload)
      if (state.active === action.payload) state.active = state.tabs[Math.max(0, index - 1)]?.id ?? null
    },
    moveTab: (state, action: PayloadAction<{ from: string; to: string }>) =>
      moveItem(state.tabs, action.payload),
  },
})

export const editorActions = editorSlice.actions
