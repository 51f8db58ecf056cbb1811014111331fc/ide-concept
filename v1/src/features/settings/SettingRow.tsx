import type * as React from 'react'
import { createContext, useContext } from 'react'

export const SearchQuery = createContext('')

export function SettingRow({
  label,
  hint,
  children,
}: {
  label: string
  hint?: string
  children: React.ReactNode
}) {
  const q = useContext(SearchQuery).trim().toLowerCase()
  if (q && !`${label} ${hint ?? ''}`.toLowerCase().includes(q)) return null
  return (
    <div
      data-setting-row
      className="flex items-center gap-4 border-t border-border py-3 first-of-type:border-t-0"
    >
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="text-[13.5px]">{label}</span>
        {hint && <span className="text-[12.5px] text-muted-foreground">{hint}</span>}
      </div>
      {children}
    </div>
  )
}
