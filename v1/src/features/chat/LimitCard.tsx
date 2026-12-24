import { useAppDispatch } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { Button } from '@/shared/ui/Button'
import { Clock, Cpu } from 'lucide-react'

export function LimitCard() {
  const dispatch = useAppDispatch()
  return (
    <div
      role="alert"
      className="flex flex-col gap-1.5 rounded-xl border border-border-strong bg-card px-3.5 py-3 text-[13px]"
    >
      <span className="flex items-center gap-2 font-medium">
        <Clock className="size-[15px] text-warning" />
        Free limit reached
      </span>
      <span className="text-muted-foreground">
        OpenCode limits how much the free model can be used. Your message is sent when the limit resets, in 12
        minutes, or you can switch to another model now.
      </span>
      <Button
        size="sm"
        variant="outline"
        className="mt-0.5 self-start"
        onClick={() => dispatch(uiActions.toggleContext())}
      >
        <Cpu />
        Switch model
      </Button>
    </div>
  )
}
