import { useAppDispatch } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { cn } from '@/shared/lib/cn'
import { useDismiss } from '@/shared/lib/useDismiss'
import { Button } from '@/shared/ui/Button'
import { GitBranch, GitBranchPlus, X } from 'lucide-react'
import { useRef, useState } from 'react'

export function NoGitCrumb() {
  const dispatch = useAppDispatch()
  const [open, setOpen] = useState(false)
  const ref = useRef<HTMLDivElement>(null)
  useDismiss(open, [ref], () => setOpen(false))
  return (
    <div ref={ref} className="relative h-full">
      <button
        onClick={() => setOpen(!open)}
        aria-expanded={open}
        className={cn(
          'flex h-full cursor-pointer items-center gap-1.5 rounded-md px-2 text-muted-foreground hover:bg-accent',
          open && 'bg-accent',
        )}
      >
        <GitBranch className="size-3.5 shrink-0" />
        No git
      </button>
      {open && (
        <div
          role="dialog"
          aria-label="Not a git repository"
          className="absolute left-0 top-8 z-50 flex w-[340px] flex-col gap-2.5 rounded-[10px] border border-border-strong bg-popover p-3.5 text-[13px] shadow-[0_16px_40px_-14px_rgba(0,0,0,.45)]"
        >
          <span className="text-[13.5px] font-semibold">This folder isn't a git repository</span>
          <span className="text-[12.5px] leading-[1.5] text-muted-foreground">
            The agent can still read and edit files. Without git you can't commit, push, or undo what it
            changed.
          </span>
          <div className="flex justify-end gap-2 pt-0.5">
            <Button size="sm" variant="ghost" onClick={() => setOpen(false)}>
              <X />
              Not now
            </Button>
            <Button
              size="sm"
              onClick={() => {
                dispatch(uiActions.initGit())
                setOpen(false)
              }}
            >
              <GitBranchPlus />
              Initialize git
            </Button>
          </div>
        </div>
      )}
    </div>
  )
}
