import { cn } from '@/shared/lib/cn'
import * as ProgressPrimitive from '@radix-ui/react-progress'

export function Progress({ value, className }: { value: number; className?: string }) {
  return (
    <ProgressPrimitive.Root
      value={value}
      className={cn('relative h-1 w-full overflow-hidden rounded-full bg-border', className)}
    >
      <ProgressPrimitive.Indicator
        className="h-full bg-success transition-all"
        style={{ width: `${value}%` }}
      />
    </ProgressPrimitive.Root>
  )
}
