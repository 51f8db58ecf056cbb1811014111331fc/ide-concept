import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { agentActions } from '@/features/agents/agentsSlice'
import {
  isShown,
  type Filter,
  type Item,
  type Kind,
  type Selection,
  type Update,
} from '@/features/agents/items'
import { skillActions } from '@/features/agents/skillsSlice'
import type { Agent, Skill } from '@/features/agents/types'
import { MODELS } from '@/features/chat/options'
import { useState } from 'react'

const AGENT_DEFAULTS = {
  skills: [],
  model: MODELS[0],
  thinking: 'medium',
  canEdit: 'Ask first',
  canRun: 'Ask first',
} as const

const newItem = (kind: Kind, id: string, projects: string[]): Item => {
  const skill: Skill = { id, name: '', when: '', instructions: '', on: true, personal: false, projects }
  return kind === 'agent' ? { ...skill, ...AGENT_DEFAULTS, skills: [] } : skill
}

export function useAgentsDialog() {
  const dispatch = useAppDispatch()
  const agents = useAppSelector((state) => state.agents.list)
  const skills = useAppSelector((state) => state.skills.list)
  const projects = useAppSelector((state) => state.agents.projects)
  const [selection, setSelection] = useState<Selection>({ kind: 'agent', id: agents[0]?.id ?? '' })
  const [filter, setFilter] = useState<Filter>('all')
  const [draft, setDraft] = useState<{ kind: Kind; item: Item } | null>(null)

  const { kind, id } = selection
  const lists: Record<Kind, Item[]> = { agent: agents, skill: skills }
  const isDraft = draft?.kind === kind && draft.item.id === id
  const item = isDraft ? draft.item : lists[kind].find((other) => other.id === id)
  const nameTaken =
    !!item?.name && lists[kind].some((other) => other.id !== item.id && other.name === item.name)
  const canCreate = isDraft && !!draft.item.name && !nameTaken

  const selectFirst = (except?: string) =>
    setSelection({ kind, id: lists[kind].find((other) => other.id !== except)?.id ?? '' })

  const select = (next: Selection) => {
    setSelection(next)
    if (next.id !== draft?.item.id) setDraft(null)
  }

  const startDraft = (draftKind: Kind) => {
    if (draft?.kind === draftKind) return select({ kind: draftKind, id: draft.item.id })
    const draftId = `${draftKind}-${Date.now()}`
    const project = projects.find(({ name }) => name === filter) ?? projects[0]
    setDraft({ kind: draftKind, item: newItem(draftKind, draftId, [project.name]) })
    setSelection({ kind: draftKind, id: draftId })
  }

  const saveDraft = () => {
    if (!draft || !canCreate) return
    if (draft.kind === 'agent') dispatch(agentActions.add(draft.item as Agent))
    else dispatch(skillActions.add(draft.item))
    setDraft(null)
  }

  const discardDraft = () => {
    setDraft(null)
    selectFirst()
  }

  const remove = () => {
    dispatch(kind === 'agent' ? agentActions.remove(id) : skillActions.remove(id))
    selectFirst(id)
  }

  const update: Update = (patch) => {
    if (isDraft) setDraft({ kind, item: { ...draft.item, ...patch } })
    else dispatch(kind === 'agent' ? agentActions.update({ id, patch }) : skillActions.update({ id, patch }))
  }

  return {
    selection,
    item,
    filter,
    draft,
    isDraft,
    nameTaken,
    canCreate,
    shown: (listKind: Kind) => lists[listKind].filter((other) => isShown(other, filter)),
    setFilter,
    select,
    startDraft,
    saveDraft,
    discardDraft,
    remove,
    update,
  }
}

export type AgentsDialogState = ReturnType<typeof useAgentsDialog>
