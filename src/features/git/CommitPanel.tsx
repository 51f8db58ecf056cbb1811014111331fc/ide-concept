import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { editorActions } from '@/features/editor/slice'
import { CHANGE_KINDS, CHANGED_FILES, type ChangedFile } from '@/features/git/changes'
import { CommitFooter } from '@/features/git/CommitFooter'
import { CommitMessage } from '@/features/git/CommitMessage'
import { gitActions } from '@/features/git/slice'
import { cn } from '@/shared/lib/cn'
import { FileIcon } from '@/shared/ui/FileIcon'
import { Check, Diff } from 'lucide-react'
import type { MouseEvent } from 'react'

const ROW_CLASS =
  'flex h-[30px] w-full cursor-pointer items-center gap-2 rounded-md px-2 text-left hover:bg-accent'

export function CommitPanel({ onDone }: { onDone: () => void }) {
  const dispatch = useAppDispatch()
  const openFile = (path: string) => {
    dispatch(editorActions.openFile(path))
    onDone()
  }
  const reviewAll = () => {
    dispatch(editorActions.openSpecial('changes'))
    onDone()
  }
  return (
    <>
      <CommitMessage />
      {CHANGED_FILES.map((file) => (
        <ChangedFileRow key={file.path} file={file} onOpen={() => openFile(file.path)} />
      ))}
      <div className="my-1 h-px bg-border" />
      <button onClick={reviewAll} className={ROW_CLASS}>
        <Diff className="size-3.5 text-muted-foreground" />
        Review all changes
      </button>
      <div className="my-1 h-px bg-border" />
      <CommitFooter onDone={onDone} />
    </>
  )
}

function ChangedFileRow({ file, onOpen }: { file: ChangedFile; onOpen: () => void }) {
  const dispatch = useAppDispatch()
  const { path, add, del, status } = file
  const included = useAppSelector((state) => !state.git.excluded.includes(path))
  const name = path.split('/').pop()!
  const { letter, text } = CHANGE_KINDS[status]
  const toggle = (event: MouseEvent) => {
    event.stopPropagation()
    dispatch(gitActions.toggleFile(path))
  }
  return (
    <button onClick={onOpen} className={ROW_CLASS}>
      <span
        role="checkbox"
        aria-checked={included}
        aria-label={`Include ${name}`}
        onClick={toggle}
        className={cn(
          'flex size-3.5 shrink-0 items-center justify-center rounded-[4px] border',
          included ? 'border-primary bg-primary text-primary-foreground' : 'border-border-strong',
        )}
      >
        {included && <Check className="size-2.5" strokeWidth={3} />}
      </span>
      <span title={status} className={cn('w-3 shrink-0 text-[11px] leading-4 font-semibold', text)}>
        {letter}
      </span>
      <FileIcon name={name} />
      <span className={cn('flex-1 truncate', status === 'deleted' && 'text-muted-foreground line-through')}>
        {name}
      </span>
      <span className="text-[11.5px] tabular-nums text-added">+{add}</span>
      {!!del && <span className="text-[11.5px] tabular-nums text-deleted">−{del}</span>}
    </button>
  )
}
