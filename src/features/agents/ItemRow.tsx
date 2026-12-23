import { type Item, type Kind, KIND_ICON, placeLabel } from '@/features/agents/items'
import { cn } from '@/shared/lib/cn'

export function ItemRow({
  kind,
  item,
  on,
  draft,
  onClick,
}: {
  kind: Kind
  item: Item
  on: boolean
  draft?: boolean
  onClick: () => void
}) {
  const Icon = KIND_ICON[kind]
  return (
    <button
      onClick={onClick}
      aria-current={on || undefined}
      className={cn(
        'flex h-12 w-full cursor-pointer items-center gap-2.5 rounded-lg px-2.5 text-left',
        on ? 'bg-selected' : 'hover:bg-accent/50',
      )}
    >
      <Icon className={cn('size-[15px] shrink-0', on ? 'text-info' : 'text-muted-foreground')} />
      <span className="flex min-w-0 flex-1 flex-col">
        <span
          className={cn(
            'truncate font-mono text-[12.5px]',
            (!item.on || !item.name) && 'text-muted-foreground',
          )}
        >
          {item.name || `new-${kind}`}
        </span>
        <span className="truncate text-[11.5px] text-muted-foreground">
          {draft ? 'Not created yet' : `${placeLabel(item)}${item.on ? '' : ' · off'}`}
        </span>
      </span>
    </button>
  )
}
