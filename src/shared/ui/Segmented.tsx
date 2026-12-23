import { cn } from '@/shared/lib/cn'
import { Tooltip, TooltipContent, TooltipTrigger } from '@/shared/ui/Tooltip'
import type { LucideIcon } from 'lucide-react'
import { useLayoutEffect, useRef, useState } from 'react'

interface SegmentedOption {
  id: string
  label: string
  Icon?: LucideIcon
  disabled?: boolean
  dot?: string
}

interface SegmentedProps {
  label: string
  options: readonly SegmentedOption[]
  value: string | null
  onChange: (id: string) => void
  text?: boolean
}

export function Segmented({ label, options, value, onChange, text }: SegmentedProps) {
  const ref = useRef<HTMLDivElement>(null)
  const [pill, setPill] = useState<{ left: number; width: number } | null>(null)

  useLayoutEffect(() => {
    const measure = () => {
      const checked = ref.current?.querySelector<HTMLElement>('[aria-checked=true]')
      setPill(checked ? { left: checked.offsetLeft, width: checked.offsetWidth } : null)
    }
    measure()
    window.addEventListener('resize', measure)
    return () => window.removeEventListener('resize', measure)
  }, [value])

  return (
    <div
      ref={ref}
      role="radiogroup"
      aria-label={label}
      className="relative flex shrink-0 items-center gap-0.5 rounded-lg bg-muted p-0.5"
    >
      {pill && (
        <span
          aria-hidden="true"
          className="absolute top-0.5 h-6 rounded-md bg-selected shadow-sm transition-[left,width] duration-200 ease-[cubic-bezier(0.2,0,0,1)] motion-reduce:transition-none"
          style={pill}
        />
      )}
      {options.map((option) => (
        <Tooltip key={option.id}>
          <TooltipTrigger asChild>
            <button
              role="radio"
              aria-checked={value === option.id}
              aria-label={option.label}
              disabled={option.disabled}
              onClick={() => onChange(option.id)}
              className={cn(
                'relative z-10 flex h-6 cursor-pointer items-center justify-center rounded-md text-[12px] font-medium text-muted-foreground transition-colors duration-200 hover:text-foreground disabled:cursor-default disabled:opacity-40 disabled:hover:text-muted-foreground',
                text ? 'px-2.5' : 'w-7',
                value === option.id && 'text-foreground',
              )}
            >
              {text && <span>{option.label}</span>}
              {!text && option.Icon && <option.Icon className="size-3.5" />}
              {option.dot && (
                <span
                  aria-hidden="true"
                  className={cn('absolute right-1 top-1 size-1.5 rounded-full ring-2 ring-muted', option.dot)}
                />
              )}
            </button>
          </TooltipTrigger>
          <TooltipContent>{option.label}</TooltipContent>
        </Tooltip>
      ))}
    </div>
  )
}
