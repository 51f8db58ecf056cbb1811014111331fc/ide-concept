import { useAppSelector } from '@/app/hooks'
import { draftCommit } from '@/features/git/data'
import { useCommit } from '@/features/git/useCommit'
import { Button } from '@/shared/ui/Button'
import { ArrowUp, GitBranch, GitCommitHorizontal } from 'lucide-react'

export function PushStep({ onDone }: { onDone: () => void }) {
  const { message, sha } = useAppSelector((state) => state.git)
  const { push } = useCommit()
  return (
    <>
      <div className="px-2 pb-1 pt-2 text-[12px] font-medium text-muted-foreground">
        1 commit not pushed yet
      </div>
      <div className="flex h-[34px] items-center gap-2 rounded-md px-2">
        <GitCommitHorizontal className="size-3.5 shrink-0 text-muted-foreground" />
        <span className="flex-1 truncate">{message}</span>
        <span className="font-mono text-[11.5px] text-muted-foreground">{sha}</span>
      </div>
      <div className="my-1 h-px bg-border" />
      <div className="flex items-center gap-2 px-1.5 pb-1 pt-1.5">
        <span className="flex min-w-0 flex-1 items-center gap-1.5 truncate text-[12px] text-muted-foreground">
          <GitBranch className="size-3 shrink-0" />
          to origin/{draftCommit.branch}
        </span>
        <Button
          size="sm"
          onClick={() => {
            push()
            onDone()
          }}
        >
          <ArrowUp className="size-3" />
          Push
        </Button>
      </div>
    </>
  )
}
