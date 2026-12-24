import { useAppSelector } from '@/app/hooks'
import { CirclingLogo } from '@/shared/ui/Logo'
import { useEffect, useState } from 'react'

const REDRAW_MS = 250
const startedAt: Record<string, number> = {}

export function Thinking() {
  const id = useAppSelector((state) => state.session.activeId)
  startedAt[id] ??= Date.now()
  const [, redraw] = useState(0)

  useEffect(() => {
    const timer = setInterval(() => redraw((count) => count + 1), REDRAW_MS)
    return () => clearInterval(timer)
  }, [])

  return (
    <div
      role="status"
      aria-live="polite"
      className="flex items-center gap-2 text-[14px] text-muted-foreground"
    >
      <CirclingLogo size={21} className="mx-1 shrink-0 text-primary" />
      <span>Working…</span>
      <span className="tabular-nums">{Math.floor((Date.now() - startedAt[id]) / 1000)}s</span>
    </div>
  )
}
