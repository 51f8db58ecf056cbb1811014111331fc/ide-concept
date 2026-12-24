import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { Button } from '@/shared/ui/Button'
import { JoiningLogo, Logo, WorkingLogo } from '@/shared/ui/Logo'
import { Cpu, RefreshCw } from 'lucide-react'
import type * as React from 'react'

function CenteredState({
  title,
  children,
  muted,
}: {
  title: string
  children: React.ReactNode
  muted?: boolean
}) {
  return (
    <div className="flex h-full flex-col items-center justify-center gap-3 px-10 pb-10 text-center">
      {muted ? (
        <Logo size={42} className="text-muted-foreground" />
      ) : (
        <WorkingLogo working size={42} className="my-3 text-primary" />
      )}
      <span className="text-[15px] font-semibold">{title}</span>
      {children}
    </div>
  )
}

export function StartingState() {
  return (
    <CenteredState title="Getting ready">
      <span className="max-w-[300px] text-[13px] leading-[1.5] text-muted-foreground">
        OpenCode is starting. Your files are already here; you can send a message in a few seconds.
      </span>
    </CenteredState>
  )
}

export function ModelGoneState() {
  const dispatch = useAppDispatch()
  const model = useAppSelector((state) => state.session.composer.model)
  return (
    <CenteredState muted title={`${model} isn't available`}>
      <span className="max-w-[320px] text-[13px] leading-[1.5] text-muted-foreground">
        OpenCode isn't offering this model right now. Choose another model to keep going; your files and
        sessions are safe.
      </span>
      <div className="mt-1.5 flex gap-2">
        <Button onClick={() => dispatch(uiActions.toggleContext())}>
          <Cpu />
          Choose another model
        </Button>
        <Button variant="outline" onClick={() => dispatch(uiActions.setModelStatus('ok'))}>
          <RefreshCw />
          Check again
        </Button>
      </div>
    </CenteredState>
  )
}

export function EmptyState() {
  return (
    <div className="flex h-full flex-col items-center justify-center gap-4 px-6 pb-10 text-center">
      <JoiningLogo size={64} className="my-4 text-primary" />
      <div className="flex flex-col gap-1">
        <span className="text-[17px] font-semibold">What should we work on?</span>
        <span className="text-[13.5px] text-muted-foreground">todo-app · mark-done</span>
      </div>
    </div>
  )
}
