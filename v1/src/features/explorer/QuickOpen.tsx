import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { ActivityBadge } from '@/features/activity/ActivityBadge'
import { ItemIcon } from '@/features/editor/ItemIcon'
import { itemFolder, itemName, SPECIAL_ITEMS } from '@/features/editor/items'
import { editorActions, type SpecialTab } from '@/features/editor/slice'
import { quickOpenGroups } from '@/features/explorer/quickOpenGroups'
import { cn } from '@/shared/lib/cn'
import { useDismiss } from '@/shared/lib/useDismiss'
import { IconButton } from '@/shared/ui/IconButton'
import { Search, X } from 'lucide-react'
import { useLayoutEffect, useRef, useState } from 'react'

const MIN_WIDTH = 480
const INSET = 8
const TOP = 38

export function QuickOpen() {
  const dispatch = useAppDispatch()
  const { active, history } = useAppSelector((state) => state.editor)
  const [query, setQuery] = useState('')
  const [box, setBox] = useState<{ left: number; top: number; width: number }>()
  const ref = useRef<HTMLDivElement>(null)
  const close = () => dispatch(uiActions.setQuickOpen(false))
  useDismiss(true, [ref], close)

  useLayoutEffect(() => {
    const place = () => {
      const panel = ref.current?.parentElement?.getBoundingClientRect()
      if (!panel) return
      setBox({
        left: panel.left + INSET,
        top: panel.top + TOP,
        width: Math.max(panel.width - INSET * 2, MIN_WIDTH),
      })
    }
    place()
    window.addEventListener('resize', place)
    return () => window.removeEventListener('resize', place)
  }, [])

  const open = (id: string) =>
    dispatch(SPECIAL_ITEMS[id] ? editorActions.openSpecial(id as SpecialTab) : editorActions.openFile(id))
  const groups = quickOpenGroups(query, active, history)

  return (
    <div
      ref={ref}
      role="dialog"
      aria-label="Quick open"
      style={box}
      className={cn(
        'z-30 flex max-h-[min(70vh,520px)] flex-col overflow-hidden rounded-xl border border-border-strong bg-popover shadow-xl',
        box ? 'fixed' : 'absolute',
      )}
    >
      <div className="flex items-center gap-2 border-b border-border px-3">
        <Search className="size-4 text-muted-foreground" />
        <input
          autoFocus
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          aria-label="Search files"
          placeholder="Go to file, or pick from what the agent touched"
          className="h-10 flex-1 bg-transparent text-[14px] outline-none placeholder:text-muted-foreground"
        />
        <IconButton size="icon-xs" label="Close" onClick={close}>
          <X />
        </IconButton>
      </div>
      <div className="min-h-0 flex-1 overflow-auto p-1.5 scrollbar-thin">
        {groups.map(({ label, Icon, ids }) => (
          <div key={label} className="pb-1">
            <div className="flex items-center gap-1.5 px-2 pb-0.5 pt-1.5 text-[11px] font-semibold uppercase tracking-wide text-muted-foreground">
              <Icon className="size-3.5" />
              {label}
            </div>
            {ids.map((id) => (
              <button
                key={id}
                onClick={() => open(id)}
                className={cn(
                  'flex h-8 w-full cursor-pointer items-center gap-2 rounded-md px-2 text-left text-[13px] hover:bg-accent',
                  id === active && 'bg-selected',
                )}
              >
                <ItemIcon id={id} />
                <span className="shrink-0">{itemName(id)}</span>
                <span className="flex-1 truncate text-[12px] text-muted-foreground">{itemFolder(id)}</span>
                <ActivityBadge path={id} />
              </button>
            ))}
          </div>
        ))}
        {!groups.length && (
          <p className="m-0 px-3 py-4 text-[13px] text-muted-foreground">No files match “{query}”.</p>
        )}
      </div>
    </div>
  )
}
