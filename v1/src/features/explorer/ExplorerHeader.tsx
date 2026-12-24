import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { QuickOpen } from '@/features/explorer/QuickOpen'
import { explorerActions } from '@/features/explorer/slice'
import { FOLDER_PATHS } from '@/features/explorer/tree'
import { cn } from '@/shared/lib/cn'
import { IconButton } from '@/shared/ui/IconButton'
import { ChevronDown, ChevronsDownUp, ChevronsUpDown, PanelLeft, Search } from 'lucide-react'

export function ExplorerHeader() {
  const dispatch = useAppDispatch()
  const quickOpen = useAppSelector((state) => state.ui.quickOpen)
  const anyOpen = useAppSelector((state) => Object.values(state.explorer.expanded).some(Boolean))
  return (
    <div className="relative shrink-0 border-b border-border bg-panel">
      <div className="flex h-10 items-center gap-1 px-2">
        <button
          onClick={() => dispatch(uiActions.setQuickOpen(!quickOpen))}
          aria-expanded={quickOpen}
          aria-haspopup="dialog"
          className={cn(
            'flex h-7 min-w-0 flex-1 cursor-pointer items-center gap-2 rounded-md px-2.5 text-left text-[13px] text-muted-foreground hover:bg-accent hover:text-foreground',
            quickOpen && 'bg-accent text-foreground',
          )}
        >
          <Search className="size-3.5 shrink-0" />
          <span className="truncate">Find a file</span>
          <ChevronDown className="ml-auto size-3.5 shrink-0" />
        </button>
        <IconButton size="icon-xs" label="Hide project tree" onClick={() => dispatch(uiActions.toggleTree())}>
          <PanelLeft />
        </IconButton>
        {anyOpen ? (
          <IconButton
            size="icon-xs"
            label="Collapse all"
            onClick={() => dispatch(explorerActions.collapseAll())}
          >
            <ChevronsDownUp />
          </IconButton>
        ) : (
          <IconButton
            size="icon-xs"
            label="Expand all"
            onClick={() => dispatch(explorerActions.expandAll(FOLDER_PATHS))}
          >
            <ChevronsUpDown />
          </IconButton>
        )}
      </div>
      {quickOpen && <QuickOpen />}
    </div>
  )
}
