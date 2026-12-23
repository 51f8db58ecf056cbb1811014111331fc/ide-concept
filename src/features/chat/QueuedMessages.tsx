import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { sessionActions } from '@/features/chat/slice'

export function QueuedMessages() {
  const dispatch = useAppDispatch()
  const { running, queued } = useAppSelector((state) => state.session)
  if (!running) return null
  return queued.map((message, index) => (
    <div key={index} className="flex flex-col items-end gap-1">
      <div className="max-w-[85%] rounded-2xl border border-dashed border-border-strong px-4 py-2.5 text-muted-foreground">
        {message}
      </div>
      <div className="flex items-center gap-3 text-[12.5px] text-muted-foreground">
        <span>Queued · runs after this step</span>
        <button
          className="cursor-pointer text-info hover:underline"
          onClick={() => dispatch(sessionActions.unqueue(index))}
        >
          Send now
        </button>
        <button
          className="cursor-pointer hover:text-foreground"
          onClick={() => dispatch(sessionActions.unqueue(index))}
        >
          Remove
        </button>
      </div>
    </div>
  ))
}
