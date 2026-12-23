import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { Button } from '@/shared/ui/Button'
import { RefreshCw } from 'lucide-react'

export function ReconnectBar() {
  const dispatch = useAppDispatch()
  const connection = useAppSelector((state) => state.ui.connection)
  if (connection !== 'reconnecting') return null
  return (
    <div
      role="status"
      className="flex h-9 shrink-0 items-center gap-2.5 border-b border-border bg-warning/10 px-3.5 text-[13px]"
    >
      <span aria-hidden="true" className="size-[7px] animate-pulse rounded-full bg-warning" />
      <span className="min-w-0 flex-1 truncate">
        Lost the connection to OpenCode. Reconnecting… The agent keeps working on the server; you'll see its
        changes once it's back.
      </span>
      <Button
        size="xs"
        variant="outline"
        className="bg-card"
        onClick={() => dispatch(uiActions.setConnection('ready'))}
      >
        <RefreshCw />
        Try now
      </Button>
    </div>
  )
}
