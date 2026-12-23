import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { AGENTS, MODELS, PERMISSIONS, REASONING } from '@/features/chat/options'
import { sessionActions } from '@/features/chat/slice'
import { capitalize } from '@/shared/lib/capitalize'
import { IconButton } from '@/shared/ui/IconButton'
import { Progress } from '@/shared/ui/Progress'
import { Segmented } from '@/shared/ui/Segmented'
import { Select } from '@/shared/ui/Select'
import { X } from 'lucide-react'
import { useEffect, useRef, type ReactNode } from 'react'

const CONTEXT_USED = 6.4

function InlineRow({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex h-10 items-center gap-3 px-2 text-[13.5px]">
      <span className="w-[84px] shrink-0">{label}</span>
      <div className="flex min-w-0 flex-1 [&_[role=radio]]:flex-1 [&_[role=radio]]:basis-0 [&_[role=radio]]:px-1 [&_[role=radiogroup]]:w-full">
        {children}
      </div>
    </div>
  )
}

export function SessionSettings() {
  const dispatch = useAppDispatch()
  const open = useAppSelector((state) => state.ui.contextOpen)
  const { model, reasoning, agent, permissionMode } = useAppSelector((state) => state.session.composer)
  const ref = useRef<HTMLElement>(null)

  useEffect(() => {
    if (open) ref.current?.focus()
  }, [open])

  if (!open) return null

  const set = (patch: Parameters<typeof sessionActions.setComposer>[0]) =>
    dispatch(sessionActions.setComposer(patch))
  const close = () => dispatch(uiActions.toggleContext())

  return (
    <aside
      ref={ref}
      aria-label="Session settings"
      tabIndex={-1}
      onKeyDown={(event) => {
        if (event.key !== 'Escape') return
        event.preventDefault()
        close()
      }}
      className="absolute right-3 top-3 z-30 flex max-h-[calc(100%-24px)] w-[min(340px,calc(100%-24px))] flex-col overflow-hidden rounded-xl border border-border-strong bg-panel shadow-[0_16px_40px_-12px_rgba(0,0,0,.45)] outline-none"
    >
      <div className="flex h-12 shrink-0 items-center gap-2 border-b border-border pl-4 pr-2.5">
        <span className="flex-1 text-[14px] font-semibold">Session</span>
        <IconButton label="Close session settings" onClick={close}>
          <X />
        </IconButton>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto px-2.5 pb-3 pt-2">
        <InlineRow label="Model">
          <Select
            value={model}
            options={MODELS}
            width="h-7 w-full px-2"
            onChange={(next) => {
              set({ model: next })
              dispatch(uiActions.setModelStatus('ok'))
            }}
          />
        </InlineRow>
        <InlineRow label="Reasoning">
          <Segmented
            text
            label="Reasoning"
            options={REASONING.map((id) => ({ id, label: capitalize(id) }))}
            value={reasoning}
            onChange={(next) => set({ reasoning: next })}
          />
        </InlineRow>
        <InlineRow label="Agent">
          <Segmented
            text
            label="Agent"
            options={AGENTS.map(({ name }) => ({ id: name, label: name }))}
            value={agent}
            onChange={(next) => set({ agent: next })}
          />
        </InlineRow>
        <InlineRow label="Permissions">
          <Select
            value={permissionMode}
            options={PERMISSIONS.map(({ name }) => name)}
            hints={PERMISSIONS.map(({ hint }) => hint)}
            width="h-7 w-full px-2"
            menuWidth="w-64"
            onChange={(next) => set({ permissionMode: next })}
          />
        </InlineRow>
      </div>
      <div className="flex shrink-0 items-center gap-3 border-t border-border px-4 py-3 text-[12.5px] text-muted-foreground">
        <span className="text-foreground">Context {CONTEXT_USED}%</span>
        <Progress value={CONTEXT_USED} className="flex-1" />
        <span>$0.28 of $50</span>
      </div>
    </aside>
  )
}
