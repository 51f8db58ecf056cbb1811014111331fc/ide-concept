import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { AgentRow } from '@/features/chat/AgentRow'
import { ExampleSteps } from '@/features/chat/ExampleSteps'
import { InlineCode } from '@/features/chat/InlineCode'
import { LimitCard } from '@/features/chat/LimitCard'
import { PermissionStep } from '@/features/chat/PermissionStep'
import { QueuedMessages } from '@/features/chat/QueuedMessages'
import { RestoreDialog, RestoredNotice } from '@/features/chat/Restore'
import { Thinking } from '@/features/chat/Thinking'
import { editorActions } from '@/features/editor/slice'
import { CheckpointCard } from '@/features/git/CheckpointCard'
import { cn } from '@/shared/lib/cn'
import { Button } from '@/shared/ui/Button'
import { RotateCcw } from 'lucide-react'
import { useState } from 'react'

export function ExampleChat() {
  const [restore, setRestore] = useState<'idle' | 'confirm' | 'restored'>('idle')
  const cancel = () => setRestore('idle')
  return (
    <div className="mx-auto flex max-w-[720px] flex-col gap-4 px-5 pb-3 pt-5 text-[15px] leading-[1.6]">
      {restore === 'restored' && <RestoredNotice onUndo={cancel} />}
      <div className="group relative max-w-[85%] self-end">
        <div
          className={cn(
            'rounded-2xl bg-user-bubble px-4 py-2.5',
            restore === 'confirm' && 'outline-2 outline-ring outline',
          )}
        >
          Let me mark a todo as done by clicking it. Add a test.
        </div>
        {restore !== 'restored' && (
          <Button
            size="xs"
            variant="outline"
            className="absolute right-0 top-full z-10 mt-1 bg-card opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
            onClick={() => setRestore('confirm')}
          >
            <RotateCcw />
            Restore to before this
          </Button>
        )}
      </div>
      {restore === 'confirm' && <RestoreDialog onCancel={cancel} onRestore={() => setRestore('restored')} />}
      {restore !== 'restored' && <Reply />}
    </div>
  )
}

function Reply() {
  const dispatch = useAppDispatch()
  return (
    <>
      <AgentRow>
        <p className="m-0">
          Todos are saved in{' '}
          <button
            onClick={() => dispatch(editorActions.openFile('src/storage.ts'))}
            className="cursor-pointer rounded bg-code px-1 py-px font-mono text-[12.5px] text-info underline decoration-info/40 underline-offset-2 hover:decoration-info"
          >
            storage.ts:9
          </button>
          , so I'll add <InlineCode>toggle()</InlineCode> next to <InlineCode>add()</InlineCode> and save the
          same way.
        </p>
        <ExampleSteps />
        <PermissionStep />
        <p className="m-0">You can click a todo to mark it as done. Click again to undo.</p>
      </AgentRow>
      <AgentStatus />
      <QueuedMessages />
    </>
  )
}

function AgentStatus() {
  const running = useAppSelector((state) => state.session.running)
  const { modelStatus, connection } = useAppSelector((state) => state.ui)
  if (modelStatus === 'limited') return <LimitCard />
  if (!running) return <CheckpointCard />
  if (connection === 'reconnecting')
    return <p className="m-0 text-[12.5px] text-muted-foreground">Waiting for OpenCode to come back</p>
  return <Thinking />
}
