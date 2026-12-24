import { cn } from '@/shared/lib/cn'
import { Check } from 'lucide-react'
import type * as React from 'react'

export const FIELD_CLASS =
  'w-full rounded-lg border border-border-strong bg-transparent px-2.5 text-[13px] outline-none focus:border-ring'

export function Section({
  title,
  hint,
  children,
}: {
  title: string
  hint: string
  children: React.ReactNode
}) {
  return (
    <section aria-label={title} className="border-t border-border px-6 py-5 first:border-t-0">
      <h3 className="m-0 text-[13.5px] font-semibold">{title}</h3>
      <p className="m-0 mt-0.5 text-[12.5px] text-muted-foreground">{hint}</p>
      <div className="flex flex-col gap-4 pt-3.5">{children}</div>
    </section>
  )
}

export function Field({
  label,
  hint,
  error,
  children,
}: {
  label: string
  hint?: string
  error?: boolean
  children: React.ReactNode
}) {
  return (
    <label className="flex min-w-0 flex-col gap-1.5">
      <span className="text-[12.5px] font-medium">{label}</span>
      {children}
      {hint && (
        <span className={cn('text-[12px]', error ? 'text-deleted' : 'text-muted-foreground')}>{hint}</span>
      )}
    </label>
  )
}

export function Checkbox({ on, label, onClick }: { on: boolean; label: string; onClick: () => void }) {
  return (
    <button
      role="checkbox"
      aria-checked={on}
      aria-label={label}
      onClick={onClick}
      className={cn(
        'flex size-4 shrink-0 cursor-pointer items-center justify-center rounded',
        on ? 'bg-info text-primary-foreground' : 'border-[1.5px] border-border-strong',
      )}
    >
      {on && <Check className="size-3" strokeWidth={3} />}
    </button>
  )
}

export function Radio({
  on,
  title,
  hint,
  onClick,
}: {
  on: boolean
  title: string
  hint: string
  onClick: () => void
}) {
  return (
    <button
      role="radio"
      aria-checked={on}
      onClick={onClick}
      className="flex cursor-pointer gap-2.5 py-1 text-left"
    >
      <span
        className={cn(
          'mt-0.5 flex size-4 shrink-0 items-center justify-center rounded-full',
          on ? 'bg-info' : 'border-[1.5px] border-border-strong',
        )}
      >
        {on && <span className="size-1.5 rounded-full bg-primary-foreground" />}
      </span>
      <span className="flex flex-col gap-0.5">
        <span className="text-[13px] font-medium">{title}</span>
        <span className="text-[12px] text-muted-foreground">{hint}</span>
      </span>
    </button>
  )
}
