import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { gitActions } from '@/features/git/slice'

export function CommitMessage() {
  const dispatch = useAppDispatch()
  const message = useAppSelector((state) => state.git.message)
  return (
    <div className="m-1 mb-1.5 rounded-lg border border-border-strong px-2.5 py-1.5 focus-within:border-ring">
      <input
        value={message}
        onChange={(event) => dispatch(gitActions.setMessage(event.target.value))}
        aria-label="Commit message"
        placeholder="Commit message"
        className="h-6 w-full bg-transparent text-[13px] font-medium outline-none placeholder:font-normal placeholder:text-muted-foreground"
      />
    </div>
  )
}
