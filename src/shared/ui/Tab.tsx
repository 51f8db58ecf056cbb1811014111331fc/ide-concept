import { cn } from '@/shared/lib/cn'
import { GripVertical, X } from 'lucide-react'
import type { ComponentProps, MouseEventHandler, ReactNode } from 'react'

interface TabProps extends ComponentProps<'div'> {
  active: boolean
  dragged: boolean
}

export function Tab({ active, dragged, className, ...props }: TabProps) {
  return (
    <div
      role="tab"
      tabIndex={0}
      aria-selected={active}
      draggable
      onDragOver={(event) => event.preventDefault()}
      className={cn(
        'group flex h-7 shrink-0 cursor-pointer items-center gap-2 rounded-md border pl-2 pr-1 text-[12.5px] transition-colors duration-150',
        active
          ? 'border-primary/60 bg-primary/15 text-foreground'
          : 'border-border-strong text-muted-foreground hover:border-muted-foreground/50 hover:text-foreground',
        dragged && 'opacity-50',
        className,
      )}
      {...props}
    />
  )
}

export function TabGrip({ className, children }: { className?: string; children: ReactNode }) {
  return (
    <span className={cn('relative flex shrink-0 items-center justify-center', className)}>
      <span className="flex items-center group-hover:invisible">{children}</span>
      <GripVertical
        aria-hidden="true"
        className="invisible absolute size-3.5 cursor-grab text-muted-foreground group-hover:visible"
      />
    </span>
  )
}

interface TabCloseButtonProps {
  label: string
  visible: boolean
  onClick: MouseEventHandler
}

export function TabCloseButton({ label, visible, onClick }: TabCloseButtonProps) {
  return (
    <span
      role="button"
      aria-label={label}
      onClick={onClick}
      className={cn(
        'flex size-4 shrink-0 items-center justify-center rounded text-muted-foreground hover:bg-accent hover:text-foreground',
        visible ? 'opacity-100' : 'opacity-0 group-hover:opacity-100',
      )}
    >
      <X className="size-3" />
    </span>
  )
}
