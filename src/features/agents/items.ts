import type { Agent, Skill } from '@/features/agents/types'
import { ScrollText, Workflow } from 'lucide-react'

export type Kind = 'agent' | 'skill'

export type Item = Agent | Skill

export type Selection = { kind: Kind; id: string }

export type Update = (patch: Partial<Agent> & Partial<Skill>) => void

export type Filter = string

export const KIND_ICON = { agent: Workflow, skill: ScrollText }

export const slug = (name: string) => name.replace(/\s+/g, '-').toLowerCase()

export const placeLabel = ({ personal, projects }: Item) =>
  personal ? 'Personal' : projects.join(', ') || 'No project'

export const isShown = ({ personal, projects }: Item, filter: Filter) => {
  if (filter === 'all') return true
  return filter === 'personal' ? personal : !personal && projects.includes(filter)
}

export const matchesQuery = ({ name, when }: Item, query: string) =>
  `${name} ${when}`.toLowerCase().includes(query)
