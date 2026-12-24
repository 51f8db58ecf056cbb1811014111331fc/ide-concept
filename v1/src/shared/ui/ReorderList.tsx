import { cn } from '@/shared/lib/cn'
import { useEdgeFade } from '@/shared/lib/useEdgeFade'
import type { OverflowItem } from '@/shared/ui/TabOverflow'
import { GripVertical, Search } from 'lucide-react'
import { useRef, useState, type DragEvent } from 'react'

interface ReorderListProps {
  items: OverflowItem[]
  activeId: string | null
  noun: string
  onSelect: (id: string) => void
  onMove: (move: { from: string; to: string }) => void
}

export function ReorderList({ items, activeId, noun, onSelect, onMove }: ReorderListProps) {
  const [filter, setFilter] = useState('')
  const [draggedId, setDraggedId] = useState<string | null>(null)
  const [insertAt, setInsertAt] = useState<number | null>(null)
  const listRef = useRef<HTMLDivElement>(null)
  const shown = items.filter((item) => item.label.toLowerCase().includes(filter.toLowerCase()))
  const fade = useEdgeFade(listRef, 'y', `${shown.length}`)

  const endDrag = () => {
    setDraggedId(null)
    setInsertAt(null)
  }

  const drop = () => {
    if (draggedId !== null && insertAt !== null) {
      const from = shown.findIndex((item) => item.id === draggedId)
      const target = from < insertAt ? shown[insertAt - 1] : shown[insertAt]
      if (target && target.id !== draggedId) onMove({ from: draggedId, to: target.id })
    }
    endDrag()
  }

  const dragOver = (event: DragEvent, index: number) => {
    const row = event.currentTarget.getBoundingClientRect()
    const inUpperHalf = event.clientY < row.top + row.height / 2
    setInsertAt(inUpperHalf ? index : index + 1)
  }

  return (
    <>
      <div className="shrink-0 pb-1">
        <label className="flex h-[30px] items-center gap-2 rounded-lg border border-border-strong px-2.5 text-muted-foreground">
          <Search className="size-3.5" />
          <input
            autoFocus
            value={filter}
            onChange={(event) => setFilter(event.target.value)}
            aria-label={`Filter ${noun}`}
            placeholder={`Filter ${items.length} ${noun}`}
            className="min-w-0 flex-1 bg-transparent text-[12.5px] text-foreground outline-none placeholder:text-muted-foreground"
          />
        </label>
      </div>
      <div
        ref={listRef}
        role="listbox"
        aria-label={noun}
        style={fade}
        className="min-h-0 flex-1 overflow-y-auto scrollbar-thin"
        onDragOver={(event) => event.preventDefault()}
        onDrop={drop}
      >
        {shown.map((item, index) => (
          <div key={item.id}>
            {insertAt === index && <DropLine />}
            <div
              role="option"
              aria-selected={item.id === activeId}
              draggable
              onDragStart={() => setDraggedId(item.id)}
              onDragOver={(event) => dragOver(event, index)}
              onDragEnd={endDrag}
              onClick={() => onSelect(item.id)}
              className={cn(
                'flex h-[26px] cursor-pointer items-center gap-1.5 rounded-md pl-0.5 pr-1.5 text-[12.5px] hover:bg-accent',
                item.id === activeId && 'bg-selected hover:bg-selected',
                draggedId === item.id && 'opacity-50',
              )}
            >
              <GripVertical
                aria-hidden="true"
                className="size-3.5 shrink-0 cursor-grab text-muted-foreground/60"
              />
              {item.lead}
              <span className="min-w-0 flex-1 truncate">{item.label}</span>
              {item.meta}
            </div>
          </div>
        ))}
        {insertAt === shown.length && <DropLine />}
        {!shown.length && (
          <p className="m-0 px-2 py-3 text-[12.5px] text-muted-foreground">
            No {noun} match “{filter}”.
          </p>
        )}
      </div>
    </>
  )
}

function DropLine() {
  return <div aria-hidden="true" className="mx-1.5 h-0.5 rounded-full bg-primary" />
}
