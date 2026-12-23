import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { sessionActions } from '@/features/chat/slice'
import { ChevronDown, ChevronRight } from 'lucide-react'
import type * as React from 'react'

export function StepGroup({
  id,
  summary,
  children,
}: {
  id: string
  summary: React.ReactNode
  children: React.ReactNode
}) {
  const dispatch = useAppDispatch()
  const open = useAppSelector((state) => !!state.session.openGroups[id])
  return (
    <div className="flex flex-col">
      <button
        onClick={() => dispatch(sessionActions.toggleGroup(id))}
        aria-expanded={open}
        className="-ml-1 flex w-fit cursor-pointer items-center gap-1.5 rounded px-1 py-0.5 text-[14px] text-muted-foreground hover:text-foreground"
      >
        {open ? <ChevronDown className="size-3.5" /> : <ChevronRight className="size-3.5" />}
        <span>{summary}</span>
      </button>
      {open && (
        <div className="ml-[7px] mt-1 flex flex-col gap-2 border-l border-border-strong pb-1 pl-4">
          {children}
        </div>
      )}
    </div>
  )
}

export function Step({ verb, children }: { verb: string; children: React.ReactNode }) {
  return (
    <div className="flex min-w-0 items-start gap-3 text-[13.5px]">
      <span className="w-11 shrink-0 pt-px text-muted-foreground">{verb}</span>
      <div className="min-w-0 flex-1">{children}</div>
    </div>
  )
}
