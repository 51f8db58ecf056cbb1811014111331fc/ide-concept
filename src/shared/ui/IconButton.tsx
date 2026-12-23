import { cn } from '@/shared/lib/cn'
import { Button } from '@/shared/ui/Button'
import { Tooltip, TooltipContent, TooltipTrigger } from '@/shared/ui/Tooltip'
import type { ComponentProps } from 'react'

interface IconButtonProps extends ComponentProps<typeof Button> {
  label: string
  tooltip?: string
  active?: boolean
}

export function IconButton({
  label,
  tooltip = label,
  active,
  className,
  size = 'icon-sm',
  ...props
}: IconButtonProps) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button
          variant="subtle"
          size={size}
          aria-label={label}
          aria-pressed={active}
          className={cn(active && 'bg-selected text-foreground', className)}
          {...props}
        />
      </TooltipTrigger>
      <TooltipContent>{tooltip}</TooltipContent>
    </Tooltip>
  )
}
