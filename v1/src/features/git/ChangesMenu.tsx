import { useAppSelector } from '@/app/hooks'
import { CHANGE_KINDS, CHANGED_FILES, type ChangedFile } from '@/features/git/changes'
import { CommitPanel } from '@/features/git/CommitPanel'
import { PushStatus } from '@/features/git/PushStatus'
import { PushStep } from '@/features/git/PushStep'
import { cn } from '@/shared/lib/cn'
import { useDismiss } from '@/shared/lib/useDismiss'
import { ArrowUp, FileDiff } from 'lucide-react'
import { useRef, useState } from 'react'

const PANEL_WIDTH = 380
const PANEL_GAP = 6
const WINDOW_EDGE = 8
const BADGE_CLASS =
  'flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[11px] leading-4 font-semibold tabular-nums'

const kinds = Object.keys(CHANGE_KINDS) as ChangedFile['status'][]
const counts = kinds
  .map((kind) => ({ kind, count: CHANGED_FILES.filter(({ status }) => status === kind).length }))
  .filter(({ count }) => count > 0)
const changesLabel = `Uncommitted changes: ${counts.map(({ kind, count }) => `${count} ${kind}`).join(', ')}`

export function ChangesMenu() {
  const [open, setOpen] = useState(false)
  const [position, setPosition] = useState({ top: 0, left: 0 })
  const buttonRef = useRef<HTMLButtonElement>(null)
  const panelRef = useRef<HTMLDivElement>(null)
  const phase = useAppSelector((state) => state.git.phase)
  const committed = phase === 'committed'
  const close = () => setOpen(false)
  useDismiss(open, [buttonRef, panelRef], close)

  if (phase !== 'dirty' && !committed) return <PushStatus />

  const toggle = () => {
    const button = buttonRef.current?.getBoundingClientRect()
    if (button)
      setPosition({
        top: button.bottom + PANEL_GAP,
        left: Math.min(button.left, window.innerWidth - PANEL_WIDTH - WINDOW_EDGE),
      })
    setOpen(!open)
  }
  const Icon = committed ? ArrowUp : FileDiff

  return (
    <>
      <button
        ref={buttonRef}
        onClick={toggle}
        aria-expanded={open}
        aria-haspopup="menu"
        aria-label={committed ? '1 commit not pushed' : changesLabel}
        className={cn(
          'flex h-full shrink-0 cursor-pointer items-center gap-1.5 rounded-md px-2 hover:bg-accent',
          open && 'bg-accent',
        )}
      >
        <Icon className="size-3.5 shrink-0 text-muted-foreground" />
        <span className="flex gap-[3px]">
          {committed ? (
            <span className={cn(BADGE_CLASS, 'bg-primary text-primary-foreground')}>1</span>
          ) : (
            counts.map(({ kind, count }) => (
              <span key={kind} className={cn(BADGE_CLASS, 'text-background', CHANGE_KINDS[kind].bg)}>
                {count}
              </span>
            ))
          )}
        </span>
      </button>
      {open && (
        <div
          ref={panelRef}
          role="dialog"
          aria-label="Commit and push"
          style={{ ...position, width: PANEL_WIDTH }}
          className="fixed z-50 flex flex-col rounded-[10px] border border-border-strong bg-popover p-1 text-[13px] shadow-[0_16px_40px_-14px_rgba(0,0,0,.35)]"
        >
          {committed ? <PushStep onDone={close} /> : <CommitPanel onDone={close} />}
        </div>
      )}
    </>
  )
}
