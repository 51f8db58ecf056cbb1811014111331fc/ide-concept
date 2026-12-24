import { WorkingLogo } from '@/shared/ui/Logo'
import type { ReactNode } from 'react'

export function AgentRow({ working = false, children }: { working?: boolean; children: ReactNode }) {
  return (
    <div className="flex items-start gap-3">
      <WorkingLogo working={working} size={18} className="mt-1.5 shrink-0 text-primary" />
      <div className="flex min-w-0 flex-1 flex-col gap-4">{children}</div>
    </div>
  )
}
