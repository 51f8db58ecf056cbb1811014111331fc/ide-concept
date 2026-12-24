import { agentActivity } from '@/features/activity/data'
import { sampleFiles } from '@/features/editor/data'
import { itemName } from '@/features/editor/items'
import { relatedFiles } from '@/features/explorer/data'
import {
  CornerDownRight,
  Eye,
  FlaskConical,
  Import,
  RotateCcwClock,
  Search,
  type LucideIcon,
} from 'lucide-react'

interface Group {
  label: string
  Icon: LucideIcon
  ids: string[]
}

const MAX_RECENT = 5

const READ_FILES = Object.keys(agentActivity).filter((path) => agentActivity[path].kind === 'read')

export function quickOpenGroups(query: string, active: string | null, history: string[]): Group[] {
  const groups: Group[] = query
    ? [{ label: 'Files', Icon: Search, ids: filesMatching(query) }]
    : [
        { label: 'Recent', Icon: RotateCcwClock, ids: recentFiles(active, history) },
        ...groupsRelatedTo(active),
        { label: 'Agent read', Icon: Eye, ids: READ_FILES },
      ]
  return groups.filter(({ ids }) => ids.length)
}

const filesMatching = (query: string) =>
  Object.keys(sampleFiles).filter((path) => path.toLowerCase().includes(query.toLowerCase()))

const recentFiles = (active: string | null, history: string[]) =>
  [...new Set(history.toReversed())].filter((id) => id !== active).slice(0, MAX_RECENT)

function groupsRelatedTo(active: string | null): Group[] {
  const related = active && relatedFiles[active]
  if (!related) return []
  return [
    { label: `Imported by ${itemName(active)}`, Icon: Import, ids: related.imports },
    { label: 'Uses it', Icon: CornerDownRight, ids: related.usedBy },
    { label: 'Tests', Icon: FlaskConical, ids: related.tests },
  ]
}
