import { useAppDispatch } from '@/app/hooks'
import { ChangeCounts } from '@/features/activity/ChangeCounts'
import { agentActivity } from '@/features/activity/data'
import { sampleSessions, type SessionItem } from '@/features/chat/data'
import { sessionActions } from '@/features/chat/slice'
import { sampleFiles } from '@/features/editor/data'
import { editorActions } from '@/features/editor/slice'
import { FILES, parentOf } from '@/features/explorer/tree'
import type { SearchScope } from '@/features/search/scopes'
import { FileIcon } from '@/shared/ui/FileIcon'
import { Tile } from '@/shared/ui/Tile'
import { FileDiff, Layers, Plus, TextSearch } from 'lucide-react'
import { useMemo, type ReactNode } from 'react'

export interface SearchItem {
  id: string
  group: string
  title: string
  subtitle?: string
  accessory?: ReactNode
  icon: ReactNode
  primary: string
  run: () => void
  path?: string
  line?: number
}

type Dispatch = ReturnType<typeof useAppDispatch>
type Search = (text: string, limited: boolean, dispatch: Dispatch) => SearchItem[]

const MIN_CODE_QUERY = 2
const RECENT_SESSIONS = 3
const LIMITS = { files: { limited: 5, full: 20 }, code: { limited: 6, full: 30 } }

const SESSION_COLORS: Partial<Record<SessionItem['status'], string>> = {
  running: 'bg-primary/15 text-primary',
  waiting: 'bg-warning/15 text-warning',
}

const COMMANDS = [
  {
    title: 'New session',
    subtitle: 'Start a fresh task in this project',
    Icon: Plus,
    action: sessionActions.newSession,
  },
  {
    title: 'Review changes',
    subtitle: '3 files changed by the agent',
    Icon: FileDiff,
    action: () => editorActions.openSpecial('changes'),
  },
]

const searchFiles: Search = (text, limited, dispatch) =>
  FILES.filter(({ path }) =>
    text ? path.toLowerCase().includes(text) : agentActivity[path]?.kind === 'changed',
  )
    .slice(0, limited ? LIMITS.files.limited : LIMITS.files.full)
    .map(({ path, name }) => ({
      id: `file:${path}`,
      group: text ? 'Files' : 'Agent changed',
      title: name,
      subtitle: parentOf(path) ?? 'root',
      accessory: <ChangeCounts path={path} />,
      icon: <FileIcon name={name} className="size-4 text-[8px]" />,
      primary: 'Open file',
      path,
      run: () => dispatch(editorActions.openFile(path)),
    }))

const searchCode: Search = (text, limited, dispatch) => {
  if (text.length < MIN_CODE_QUERY) return []
  return Object.entries(sampleFiles)
    .flatMap(([path, lines]) => lines.map(([code], line) => ({ path, code, line })))
    .filter(({ code }) => code.toLowerCase().includes(text))
    .slice(0, limited ? LIMITS.code.limited : LIMITS.code.full)
    .map(({ path, code, line }) => ({
      id: `code:${path}:${line}`,
      group: 'In code',
      title: code.trim(),
      subtitle: `${path.split('/').pop()}:${line + 1}`,
      icon: (
        <Tile>
          <TextSearch />
        </Tile>
      ),
      primary: 'Go to line',
      path,
      line,
      run: () => dispatch(editorActions.openFile(path)),
    }))
}

const searchSessions: Search = (text, _limited, dispatch) => {
  const matches = text
    ? sampleSessions.filter(
        ({ title, branch }) => title.toLowerCase().includes(text) || branch.includes(text),
      )
    : sampleSessions.slice(0, RECENT_SESSIONS)
  return matches.map(({ id, title, branch, age, status }) => ({
    id: `session:${id}`,
    group: text ? 'Sessions' : 'Recent sessions',
    title,
    subtitle: branch,
    accessory: <span className="text-[11.5px] text-muted-foreground">{age}</span>,
    icon: (
      <Tile className={SESSION_COLORS[status]}>
        <Layers />
      </Tile>
    ),
    primary: 'Switch to session',
    run: () => dispatch(sessionActions.selectSession(id)),
  }))
}

const searchCommands: Search = (text, _limited, dispatch) =>
  COMMANDS.filter(({ title, subtitle }) => `${title}\n${subtitle}`.toLowerCase().includes(text)).map(
    ({ title, subtitle, Icon, action }) => ({
      id: `command:${title}`,
      group: 'Commands',
      title,
      subtitle,
      icon: (
        <Tile>
          <Icon />
        </Tile>
      ),
      primary: 'Run command',
      accessory: <span className="text-[11.5px] text-muted-foreground">Command</span>,
      run: () => dispatch(action()),
    }),
  )

const SEARCHES: [SearchScope, Search][] = [
  ['files', searchFiles],
  ['code', searchCode],
  ['sessions', searchSessions],
  ['commands', searchCommands],
]

export function useSearchItems(query: string, scope: SearchScope) {
  const dispatch = useAppDispatch()
  return useMemo(() => {
    const text = query.trim().toLowerCase()
    return SEARCHES.filter(([name]) => scope === 'all' || scope === name).flatMap(([, search]) =>
      search(text, scope === 'all', dispatch),
    )
  }, [query, scope, dispatch])
}
