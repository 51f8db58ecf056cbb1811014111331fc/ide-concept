import type { Hunk, HunkState } from '@/features/review/diff'
import { DiffLines } from '@/features/review/DiffLines'
import { cn } from '@/shared/lib/cn'
import { Button } from '@/shared/ui/Button'
import { Check, Pencil, Undo2 } from 'lucide-react'

interface DiffHunkProps {
  hunk: Hunk
  split: boolean
  state: HunkState
  onState: (state: HunkState) => void
}

export function DiffHunk({ hunk, split, state, onState }: DiffHunkProps) {
  const [first] = hunk.lines
  return (
    <div className="my-1 border-y border-border">
      <div className="flex h-[30px] items-center gap-2 bg-muted/60 pl-3 pr-1.5 text-[12px] text-muted-foreground">
        <span className="flex-1">@@ line {first.newNumber || first.oldNumber} @@</span>
        {state === 'pending' ? (
          <>
            <Button size="xs" variant="ghost" className="font-sans" onClick={() => onState('undone')}>
              <Undo2 />
              Undo
            </Button>
            <Button size="xs" variant="outline" className="bg-card font-sans" onClick={() => onState('kept')}>
              <Check />
              Keep
            </Button>
          </>
        ) : (
          <>
            <span className={cn('font-sans', state === 'kept' && 'text-success')}>
              {state === 'kept' ? 'Kept' : 'Undone, file restored'}
            </span>
            <Button size="xs" variant="subtle" className="font-sans" onClick={() => onState('pending')}>
              <Pencil />
              Change
            </Button>
          </>
        )}
      </div>
      {state !== 'kept' && (
        <div className={cn(state === 'undone' && 'opacity-45')}>
          <DiffLines lines={hunk.lines} split={split} />
        </div>
      )}
    </div>
  )
}
