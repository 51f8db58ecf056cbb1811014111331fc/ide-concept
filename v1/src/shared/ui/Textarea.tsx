import { cn } from '@/shared/lib/cn'
import type * as React from 'react'

export function Textarea({ className, ...props }: React.ComponentProps<'textarea'>) {
  return (
    <textarea
      className={cn(
        'w-full resize-none bg-transparent text-[14px] outline-none placeholder:text-muted-foreground',
        className,
      )}
      {...props}
    />
  )
}
