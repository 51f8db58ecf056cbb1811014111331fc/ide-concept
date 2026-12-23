import { cn } from '@/shared/lib/cn'
import type * as React from 'react'

export function Tile({ children, className }: { children: React.ReactNode; className?: string }) {
  return (
    <span
      className={cn(
        'flex size-6 shrink-0 items-center justify-center rounded-md bg-muted text-muted-foreground [&_svg]:size-3.5',
        className,
      )}
    >
      {children}
    </span>
  )
}
