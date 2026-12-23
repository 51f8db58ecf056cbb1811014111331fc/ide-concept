import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { agentActivity } from '@/features/activity/data'
import { editorActions } from '@/features/editor/slice'
import type { TreeNode } from '@/features/explorer/data'
import { childrenOf, parentOf } from '@/features/explorer/tree'
import { cn } from '@/shared/lib/cn'
import { useHover } from '@/shared/lib/useHover'
import { FileIcon } from '@/shared/ui/FileIcon'
import { ChevronLeft, ChevronRight, Folder } from 'lucide-react'
import { useEffect, useState } from 'react'

const OPEN_DELAY_MS = 100
const CLOSE_DELAY_MS = 240

interface CrumbProps {
  label: string
  folder: string | null
  isFile: boolean
}

export function Crumb({ label, folder, isFile }: CrumbProps) {
  const { open, enter, leave, toggle } = useHover(OPEN_DELAY_MS, CLOSE_DELAY_MS)
  return (
    <span className="relative flex items-center" onMouseEnter={enter} onMouseLeave={leave}>
      <button
        onClick={toggle}
        aria-expanded={open}
        className={cn(
          'flex h-6 cursor-pointer items-center gap-1 rounded px-1.5 hover:bg-accent',
          isFile ? 'text-foreground' : 'text-muted-foreground hover:text-foreground',
          open && 'bg-accent text-foreground',
        )}
      >
        {isFile ? <FileIcon name={label} /> : <Folder className="size-3.5" />}
        {label}
      </button>
      {open && <FolderMenu root={folder} />}
    </span>
  )
}

function FolderMenu({ root }: { root: string | null }) {
  const [folder, setFolder] = useState(root)
  useEffect(() => setFolder(root), [root])
  return (
    <div
      role="menu"
      className="absolute left-0 top-7 z-30 flex max-h-80 w-56 flex-col overflow-auto rounded-lg border border-border-strong bg-popover p-1 shadow-xl scrollbar-thin animate-in fade-in-0 duration-100"
    >
      {folder !== null && folder !== root && (
        <button
          role="menuitem"
          onClick={() => setFolder(parentOf(folder))}
          className="flex h-7 cursor-pointer items-center gap-2 rounded-md px-2 text-left text-[13px] text-muted-foreground hover:bg-accent hover:text-foreground"
        >
          <ChevronLeft className="size-3.5" />
          <span className="flex-1 truncate">{folder}</span>
        </button>
      )}
      {childrenOf(folder).map((node) => (
        <FolderMenuItem key={node.path} node={node} onFolder={setFolder} />
      ))}
    </div>
  )
}

function FolderMenuItem({ node, onFolder }: { node: TreeNode; onFolder: (path: string) => void }) {
  const dispatch = useAppDispatch()
  const active = useAppSelector((state) => state.editor.active === node.path)
  const activity = agentActivity[node.path]
  const open = () => (node.dir ? onFolder(node.path) : dispatch(editorActions.openFile(node.path)))
  return (
    <button
      role="menuitem"
      onClick={open}
      className={cn(
        'flex h-7 cursor-pointer items-center gap-2 rounded-md px-2 text-left text-[13px] hover:bg-accent',
        active && 'bg-selected',
      )}
    >
      {node.dir ? <Folder className="size-3.5" /> : <FileIcon name={node.name} />}
      <span className="flex-1 truncate">{node.name}</span>
      {activity?.kind === 'changed' && <span className="text-[11px] text-added">+{activity.add}</span>}
      {node.dir && <ChevronRight className="size-3.5" />}
    </button>
  )
}
