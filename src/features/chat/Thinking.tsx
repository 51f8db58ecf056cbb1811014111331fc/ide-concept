import { useAppSelector } from '@/app/hooks'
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
      <svg
        width={28}
        height={14}
        viewBox="0 0 32 16"
        fill="currentColor"
        fillRule="evenodd"
        className="shrink-0 text-primary"
        aria-hidden="true"
      >
        <path
          className="logo-loop"
          d="M4 8a8 8 0 1 0 16 0a8 8 0 1 0 -16 0ZM12 8a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z"
        />
      </svg>
      <span>Working…</span>
      <span className="tabular-nums">{Math.floor((Date.now() - startedAt[id]) / 1000)}s</span>
    </div>
  )
}
