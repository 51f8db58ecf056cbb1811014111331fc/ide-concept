import { cn } from '@/shared/lib/cn'

interface ChoiceProps {
  on: boolean
  title: string
  hint: string
  tag?: string
  onClick: () => void
}

export function Choice({ on, title, hint, tag, onClick }: ChoiceProps) {
  return (
    <button
      role="radio"
      aria-checked={on}
      onClick={onClick}
      className={cn(
        'flex min-h-[50px] w-full cursor-pointer items-center gap-3 rounded-[10px] border px-3 py-1.5 text-left',
        on ? 'border-border-strong bg-selected' : 'border-transparent hover:bg-accent',
      )}
    >
      <span
        className={cn(
          'flex size-4 shrink-0 items-center justify-center rounded-full border-[1.5px]',
          on ? 'border-foreground' : 'border-muted-foreground/60',
        )}
      >
        {on && <span className="size-2 rounded-full bg-foreground" />}
      </span>
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="text-[13.5px] font-medium">{title}</span>
        <span className="text-[12px] text-muted-foreground">{hint}</span>
      </span>
      {tag && (
        <span
          className={cn(
            'rounded-[5px] px-1.5 py-0.5 text-[11.5px] font-medium',
            tag === 'Free' ? 'bg-success/12 text-success' : 'bg-muted text-muted-foreground',
          )}
        >
          {tag}
        </span>
      )}
    </button>
  )
}
