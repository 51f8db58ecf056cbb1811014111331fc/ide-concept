import { useDismiss } from '@/shared/lib/useDismiss'
import { IconButton } from '@/shared/ui/IconButton'
import { ReorderList } from '@/shared/ui/ReorderList'
import { List, type LucideIcon } from 'lucide-react'
import { useRef, useState, type ReactNode } from 'react'

const POPOVER_WIDTH = 290
const POPOVER_GAP = 6
const WINDOW_EDGE = 8

export interface OverflowItem {
  id: string
  label: string
  lead: ReactNode
  meta?: ReactNode
}

interface TabOverflowProps {
  items: OverflowItem[]
  hidden: number
  activeId: string | null
  noun: string
  Icon?: LucideIcon
  onSelect: (id: string) => void
  onMove: (move: { from: string; to: string }) => void
}

export function TabOverflow({
  items,
  hidden,
  activeId,
  noun,
  Icon = List,
  onSelect,
  onMove,
}: TabOverflowProps) {
  const [open, setOpen] = useState(false)
  const [position, setPosition] = useState<{ left: number; top: number }>()
  const ref = useRef<HTMLDivElement>(null)
  useDismiss(open, [ref], () => setOpen(false))

  if (hidden <= 0) return null

  const toggle = () => {
    const button = ref.current?.getBoundingClientRect()
    if (button)
      setPosition({
        left: Math.max(WINDOW_EDGE, button.right - POPOVER_WIDTH),
        top: button.bottom + POPOVER_GAP,
      })
    setOpen(!open)
  }

  return (
    <div ref={ref} className="relative shrink-0">
      <IconButton
        label={`All ${noun}`}
        active={open}
        className="w-auto gap-1 px-1.5 text-[12px] tabular-nums"
        aria-expanded={open}
        onClick={toggle}
      >
        <Icon />
        {items.length}
      </IconButton>
      {open && (
        <div
          role="dialog"
          aria-label={`All ${noun}`}
          style={{ ...position, width: POPOVER_WIDTH }}
          className="fixed z-50 flex max-h-[min(60vh,300px)] flex-col rounded-xl border border-border-strong bg-popover p-1.5 shadow-xl"
        >
          <ReorderList
            items={items}
            activeId={activeId}
            noun={noun}
            onMove={onMove}
            onSelect={(id) => {
              onSelect(id)
              setOpen(false)
            }}
          />
        </div>
      )}
    </div>
  )
}
