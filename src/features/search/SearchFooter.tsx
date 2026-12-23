import { useAppDispatch } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import type { SearchItem } from '@/features/search/useSearchItems'
import { cn } from '@/shared/lib/cn'
import { copyText } from '@/shared/lib/copyText'
import {
  Columns2,
  Copy,
  CornerDownLeft,
  Ellipsis,
  FolderTree,
  MessageSquare,
  TextSearch,
  type LucideIcon,
} from 'lucide-react'

interface SearchFooterProps {
  count: number
  item?: SearchItem
  actionsOpen: boolean
  onToggleActions: () => void
  onRun: () => void
  onClose: () => void
}

export function SearchFooter({
  count,
  item,
  actionsOpen,
  onToggleActions,
  onRun,
  onClose,
}: SearchFooterProps) {
  return (
    <div className="relative flex h-10 shrink-0 items-center gap-2 border-t border-border bg-titlebar/60 px-3 text-[12.5px] text-muted-foreground">
      <TextSearch className="size-3.5" />
      {count} results
      <div className="flex-1" />
      {item && (
        <>
          <button
            onClick={onRun}
            className="flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-2 font-medium text-foreground hover:bg-accent"
          >
            {item.primary}
            <CornerDownLeft className="size-3.5 text-muted-foreground" />
          </button>
          <span className="h-4 w-px bg-border-strong" aria-hidden="true" />
          <button
            onClick={onToggleActions}
            aria-expanded={actionsOpen}
            className={cn(
              'flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-2 hover:bg-accent hover:text-foreground',
              actionsOpen && 'bg-accent text-foreground',
            )}
          >
            Actions
            <Ellipsis className="size-3.5" />
          </button>
        </>
      )}
      {actionsOpen && item && <ActionsMenu item={item} onRun={onRun} onClose={onClose} />}
    </div>
  )
}

interface Action {
  label: string
  Icon: LucideIcon
  run: () => void
}

function ActionsMenu({ item, onRun, onClose }: { item: SearchItem; onRun: () => void; onClose: () => void }) {
  const dispatch = useAppDispatch()
  const { path } = item
  const actions: Action[] = [{ label: item.primary, Icon: CornerDownLeft, run: onRun }]
  if (path)
    actions.push(
      {
        label: 'Open beside chat',
        Icon: Columns2,
        run: () => {
          dispatch(uiActions.setLayout('split'))
          onRun()
        },
      },
      { label: 'Ask the agent about this', Icon: MessageSquare, run: onClose },
      {
        label: 'Reveal in Files',
        Icon: FolderTree,
        run: () => {
          dispatch(uiActions.showFiles())
          onClose()
        },
      },
      {
        label: 'Copy path',
        Icon: Copy,
        run: () => {
          copyText(path)
          onClose()
        },
      },
    )

  return (
    <div className="absolute bottom-11 right-2 z-10 w-60 rounded-lg border border-border-strong bg-titlebar p-1 text-foreground shadow-xl">
      <div className="truncate px-2 pb-1 pt-1.5 text-[11.5px] text-muted-foreground">{item.title}</div>
      {actions.map(({ label, Icon, run }) => (
        <button
          key={label}
          onClick={run}
          className="flex h-8 w-full cursor-pointer items-center gap-2 rounded-md px-2 text-left text-[13px] hover:bg-accent"
        >
          <Icon className="size-3.5 text-muted-foreground" />
          {label}
        </button>
      ))}
    </div>
  )
}
