import type { SearchItem } from '@/features/search/useSearchItems'
import { cn } from '@/shared/lib/cn'
import { MatchedText } from '@/shared/ui/MatchedText'
import { Search } from 'lucide-react'
import { useEffect, useRef } from 'react'

interface ResultListProps {
  items: SearchItem[]
  selected: number
  query: string
  onSelect: (index: number) => void
  onRun: (item: SearchItem) => void
}

export function ResultList({ items, selected, query, onSelect, onRun }: ResultListProps) {
  const ref = useRef<HTMLDivElement>(null)
  const groups = [...new Set(items.map((item) => item.group))]

  useEffect(() => {
    ref.current?.querySelector('[aria-selected=true]')?.scrollIntoView({ block: 'nearest' })
  }, [selected])

  return (
    <div
      ref={ref}
      role="listbox"
      aria-label="Results"
      className={cn(
        'min-h-0 overflow-y-auto px-2 py-1.5',
        items[selected] ? 'w-[52%] border-r border-border' : 'w-full',
      )}
    >
      {items.length === 0 && (
        <div className="flex h-full flex-col items-center justify-center gap-1 text-[13px] text-muted-foreground">
          <Search className="mb-1 size-6 opacity-40" />
          No results for "{query}"
        </div>
      )}
      {groups.map((group) => (
        <div key={group} className="mb-1">
          <div className="px-2 pb-1 pt-2 text-[11.5px] font-medium text-muted-foreground">{group}</div>
          {items.map(
            (item, index) =>
              item.group === group && (
                <ResultRow
                  key={item.id}
                  item={item}
                  selected={index === selected}
                  query={query.trim()}
                  onHover={() => index !== selected && onSelect(index)}
                  onRun={() => onRun(item)}
                />
              ),
          )}
        </div>
      ))}
    </div>
  )
}

interface ResultRowProps {
  item: SearchItem
  selected: boolean
  query: string
  onHover: () => void
  onRun: () => void
}

function ResultRow({ item, selected, query, onHover, onRun }: ResultRowProps) {
  return (
    <button
      role="option"
      aria-selected={selected}
      onMouseMove={onHover}
      onClick={onRun}
      className={cn(
        'flex h-10 w-full cursor-pointer items-center gap-2.5 rounded-lg px-2 text-left',
        selected && 'bg-selected',
      )}
    >
      {item.icon}
      <span className={cn('truncate text-[13.5px]', item.group === 'In code' && 'font-mono text-[12.5px]')}>
        <MatchedText text={item.title} query={query} />
      </span>
      {item.subtitle && (
        <span className="max-w-[45%] shrink-0 truncate text-[12.5px] text-muted-foreground">
          {item.subtitle}
        </span>
      )}
      <span className="ml-auto shrink-0 pl-2">{item.accessory}</span>
    </button>
  )
}
