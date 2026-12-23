import { DIFF_LINES, hunksOf, isWhitespaceOnly, type HunkState } from '@/features/review/diff'
import { DiffFileHeader } from '@/features/review/DiffFileHeader'
import { DiffHunk } from '@/features/review/DiffHunk'
import { DiffLines } from '@/features/review/DiffLines'
import { DiffToolbar } from '@/features/review/DiffToolbar'
import { SCOPE_NOTES, type DiffScope } from '@/features/review/scopes'
import { useState } from 'react'

export function DiffView() {
  const [scope, setScope] = useState<DiffScope>('session')
  const [hideWhitespace, setHideWhitespace] = useState(false)
  const [split, setSplit] = useState(false)
  const [viewed, setViewed] = useState(false)
  const [states, setStates] = useState<Record<number, HunkState>>({})

  const lines = hideWhitespace ? DIFF_LINES.filter((line) => !isWhitespaceOnly(line)) : DIFF_LINES
  const parts = hunksOf(lines)
  const hunks = parts.filter(({ changed }) => changed)
  const stateOf = (id: number) => states[id] ?? 'pending'
  const count = (state: HunkState) => hunks.filter(({ id }) => stateOf(id) === state).length
  const setAll = (state: HunkState) => setStates(Object.fromEntries(hunks.map(({ id }) => [id, state])))
  const keepAll = () => setAll('kept')
  const undoAll = () => setAll('undone')
  const pending = count('pending')

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <DiffToolbar
        scope={scope}
        onScope={setScope}
        pending={pending}
        hideWhitespace={hideWhitespace}
        onHideWhitespace={setHideWhitespace}
        split={split}
        onSplit={setSplit}
        onKeepAll={keepAll}
        onUndoAll={undoAll}
      />
      <div className="min-h-0 flex-1 overflow-auto p-3 scrollbar-thin">
        {SCOPE_NOTES[scope] && (
          <p className="m-0 mb-2 text-[12.5px] text-muted-foreground">{SCOPE_NOTES[scope]}</p>
        )}
        <div className="overflow-hidden rounded-lg border border-border">
          <DiffFileHeader
            pending={pending}
            total={hunks.length}
            restored={count('undone') === hunks.length}
            viewed={viewed}
            onViewed={setViewed}
            onKeep={keepAll}
            onUndo={undoAll}
          />
          {!viewed && (
            <div className="py-1 font-mono text-[13px] leading-[22px]">
              {parts.map((part) =>
                part.changed ? (
                  <DiffHunk
                    key={part.id}
                    hunk={part}
                    split={split}
                    state={stateOf(part.id)}
                    onState={(state) => setStates({ ...states, [part.id]: state })}
                  />
                ) : (
                  <DiffLines key={part.id} lines={part.lines} split={split} />
                ),
              )}
            </div>
          )}
        </div>
      </div>
    </div>
  )
}
