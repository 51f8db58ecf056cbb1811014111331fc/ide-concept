import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { ActivityBadge } from '@/features/activity/ActivityBadge'
import { editorActions } from '@/features/editor/slice'
import type { TreeNode } from '@/features/explorer/data'
import { explorerActions } from '@/features/explorer/slice'
import { cn } from '@/shared/lib/cn'
import { FileIcon } from '@/shared/ui/FileIcon'
import { ChevronDown, ChevronRight } from 'lucide-react'
import type { MouseEvent } from 'react'

const INDENT = 14
const PADDING = 8
const GIT_COLORS = { M: 'text-modified', A: 'text-added' }

interface TreeRowProps {
  node: TreeNode
  depth: number
  onMenu: (event: MouseEvent, node: TreeNode) => void
}

export function TreeRow({ node, depth, onMenu }: TreeRowProps) {
  const dispatch = useAppDispatch()
  const { path, name, dir, git, children } = node
  const expanded = useAppSelector((state) => !!state.explorer.expanded[path])
  const active = useAppSelector((state) => state.editor.active === path)
  const hasTab = useAppSelector((state) => state.editor.tabs.some(({ id }) => id === path))
  const Chevron = expanded ? ChevronDown : ChevronRight
  const open = () => dispatch(dir ? explorerActions.toggleDir(path) : editorActions.openFile(path))
  return (
    <>
      <button
        role="treeitem"
        aria-expanded={dir ? expanded : undefined}
        aria-selected={active}
        onContextMenu={(event) => onMenu(event, node)}
        onClick={open}
        className={cn(
          'flex h-[26px] w-full cursor-pointer items-center gap-1.5 pr-2 text-left text-[13px] hover:bg-accent',
          active && 'bg-selected hover:bg-selected',
        )}
        style={{ paddingLeft: PADDING + depth * INDENT }}
      >
        {dir ? (
          <Chevron className="size-3.5 shrink-0 text-muted-foreground" />
        ) : (
          <>
            <span className="w-3.5 shrink-0" />
            <FileIcon name={name} />
          </>
        )}
        <span
          className={cn(
            'flex-1 truncate',
            dir && 'text-muted-foreground',
            hasTab && 'font-medium',
            git && GIT_COLORS[git],
          )}
        >
          {name}
        </span>
        {!dir && <ActivityBadge path={path} />}
      </button>
      {expanded &&
        children?.map((child) => <TreeRow key={child.path} node={child} depth={depth + 1} onMenu={onMenu} />)}
    </>
  )
}
