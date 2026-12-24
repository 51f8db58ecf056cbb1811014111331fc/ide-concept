import { cn } from '@/shared/lib/cn'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/shared/ui/DropdownMenu'
import { Check, ChevronDown } from 'lucide-react'

interface SelectProps {
  value: string
  options: readonly string[]
  hints?: readonly string[]
  onChange: (value: string) => void
  width?: string
  menuWidth?: string
}

export function Select({
  value,
  options,
  hints,
  onChange,
  width = 'w-[200px]',
  menuWidth = 'min-w-[var(--radix-dropdown-menu-trigger-width)] whitespace-nowrap',
}: SelectProps) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <button
          className={cn(
            'flex h-[30px] shrink-0 cursor-pointer items-center rounded-lg border border-border-strong px-2.5 text-left text-[13px] hover:bg-accent',
            width,
          )}
        >
          <span className="flex-1 truncate">{value}</span>
          <ChevronDown className="size-3.5 text-muted-foreground" />
        </button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className={menuWidth}>
        {options.map((option, index) => (
          <DropdownMenuItem key={option} onSelect={() => onChange(option)}>
            <span className="flex size-4 items-center justify-center">
              {value === option && <Check className="size-3.5" />}
            </span>
            <span className="flex flex-col">
              <span>{option}</span>
              {hints && <span className="text-[12px] text-muted-foreground">{hints[index]}</span>}
            </span>
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
