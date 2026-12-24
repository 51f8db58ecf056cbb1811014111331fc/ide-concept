import { useAppSelector } from '@/app/hooks'
import { draftCommit } from '@/features/git/data'
import { useCommit } from '@/features/git/useCommit'
import { useIncludedFiles } from '@/features/git/useIncludedFiles'
import { Button } from '@/shared/ui/Button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/shared/ui/DropdownMenu'
import { ArrowUp, ChevronDown, GitBranch, GitCommitHorizontal } from 'lucide-react'
import { useState } from 'react'

export function CommitFooter({ onDone }: { onDone: () => void }) {
  const { commit, commitAndPush } = useCommit()
  const message = useAppSelector((state) => state.git.message)
  const files = useIncludedFiles()
  const [pushToo, setPushToo] = useState(true)
  const disabled = !message.trim() || files.length === 0
  const submit = () => {
    if (!pushToo) return commit()
    commitAndPush()
    onDone()
  }

  return (
    <div className="flex items-center gap-2 px-1.5 pb-1 pt-1.5">
      <span className="flex min-w-0 flex-1 items-center gap-1.5 truncate text-[12px] text-muted-foreground">
        <GitBranch className="size-3 shrink-0" />
        to origin/{draftCommit.branch}
      </span>
      <div className="flex">
        <Button size="sm" disabled={disabled} className="rounded-r-none" onClick={submit}>
          {pushToo ? <ArrowUp className="size-3" /> : <GitCommitHorizontal className="size-3" />}
          {pushToo ? 'Commit & Push' : 'Commit'}
        </Button>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button
              size="sm"
              disabled={disabled}
              aria-label="More commit options"
              className="ml-px rounded-l-none px-1.5"
            >
              <ChevronDown />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end" className="w-40">
            <DropdownMenuItem onSelect={() => setPushToo(true)}>Commit &amp; Push</DropdownMenuItem>
            <DropdownMenuItem onSelect={() => setPushToo(false)}>Commit only</DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
    </div>
  )
}
