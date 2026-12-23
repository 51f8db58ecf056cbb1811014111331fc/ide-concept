import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { editorActions } from '@/features/editor/slice'
import { CHANGED_FILES } from '@/features/git/changes'
import { gitActions } from '@/features/git/slice'
import { useCommit } from '@/features/git/useCommit'
import { useIncludedFiles } from '@/features/git/useIncludedFiles'
import { cn } from '@/shared/lib/cn'
import { Button } from '@/shared/ui/Button'
import { ArrowUp, Check, Diff, GitBranch } from 'lucide-react'
import type { ReactNode } from 'react'

export function CheckpointCard() {
  const gitRepo = useAppSelector((state) => state.ui.gitRepo)
  const phase = useAppSelector((state) => state.git.phase)
  if (!gitRepo) return <UntrackedCard />
  if (phase !== 'dirty') return <CommittedLine />
  return <CommitCard />
}

function UntrackedCard() {
  const dispatch = useAppDispatch()
  return (
    <div className="flex items-center gap-2.5 rounded-xl border border-border-strong bg-card px-3 py-2.5 text-[13px]">
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="font-medium">{CHANGED_FILES.length} files changed</span>
        <span className="text-[12px] text-muted-foreground">
          Not tracked by git, so this can't be undone here
        </span>
      </span>
      <Button size="sm" variant="outline" onClick={() => dispatch(editorActions.openSpecial('changes'))}>
        <Diff />
        Review changes
      </Button>
    </div>
  )
}

function CommittedLine() {
  const dispatch = useAppDispatch()
  const phase = useAppSelector((state) => state.git.phase)
  const { push } = useCommit()
  return (
    <div
      className={cn(
        'flex h-9 items-center gap-2 rounded-lg bg-card px-3 text-[13px] text-muted-foreground',
        phase === 'clean' && 'opacity-70',
      )}
    >
      {phase === 'committed' && (
        <>
          <ArrowUp className="size-3.5" />
          Committed <Sha />
          <LineAction onClick={push}>Push</LineAction>
        </>
      )}
      {phase === 'pushing' && (
        <>
          <ArrowUp className="size-3.5 text-info" />
          Pushing <Sha /> to origin
        </>
      )}
      {(phase === 'pushed' || phase === 'clean') && (
        <>
          <Check className="size-3.5 text-added" strokeWidth={2.5} />
          Pushed <Sha /> to origin
          <LineAction onClick={() => dispatch(gitActions.undo())}>Undo</LineAction>
        </>
      )}
    </div>
  )
}

function Sha() {
  const sha = useAppSelector((state) => state.git.sha)
  return <span className="font-mono text-foreground">{sha}</span>
}

function LineAction({ onClick, children }: { onClick: () => void; children: ReactNode }) {
  return (
    <button onClick={onClick} className="ml-auto cursor-pointer text-[12.5px] text-info hover:underline">
      {children}
    </button>
  )
}

function CommitCard() {
  const dispatch = useAppDispatch()
  const message = useAppSelector((state) => state.git.message)
  const files = useIncludedFiles()
  const { commit, commitAndPush } = useCommit()
  const added = files.reduce((sum, file) => sum + file.add, 0)
  const deleted = files.reduce((sum, file) => sum + file.del, 0)
  const disabled = !message.trim() || files.length === 0
  return (
    <div className="flex flex-col gap-2 rounded-xl border border-border-strong bg-card p-2.5">
      <div className="flex items-center gap-2 pl-1">
        <GitBranch className="size-3.5 shrink-0 text-info" />
        <span className="text-[14px] font-medium">Ready to commit</span>
        <span className="min-w-0 flex-1 truncate text-[12.5px] text-muted-foreground">
          {files.length} files{' '}
          <span className="tabular-nums">
            <span className="text-added">+{added}</span> <span className="text-deleted">−{deleted}</span>
          </span>
        </span>
        <Button size="sm" variant="subtle" onClick={() => dispatch(editorActions.openSpecial('changes'))}>
          Review changes
        </Button>
      </div>
      <div className="flex items-center gap-1.5">
        <input
          value={message}
          onChange={(event) => dispatch(gitActions.setMessage(event.target.value))}
          aria-label="Commit message"
          placeholder="Commit message"
          className="h-8 min-w-0 flex-1 rounded-lg border border-border-strong bg-background px-2.5 text-[13.5px] outline-none placeholder:text-muted-foreground focus:border-ring"
        />
        <Button size="sm" variant="outline" disabled={disabled} onClick={commit}>
          Commit
        </Button>
        <Button size="sm" disabled={disabled} onClick={commitAndPush}>
          <ArrowUp />
          Commit &amp; Push
        </Button>
      </div>
    </div>
  )
}
