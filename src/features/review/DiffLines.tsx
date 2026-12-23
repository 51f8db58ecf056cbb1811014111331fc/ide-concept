import { splitRows, type DiffLine } from '@/features/review/diff'
import { cn } from '@/shared/lib/cn'
import { Highlight } from '@/shared/ui/Highlight'

export function DiffLines({ lines, split }: { lines: DiffLine[]; split: boolean }) {
  if (!split)
    return lines.map((line) => (
      <div key={line.index} className="flex">
        <LineCell line={line} numbers={[line.oldNumber, line.newNumber]} />
      </div>
    ))
  return splitRows(lines).map(({ left, right }, row) => (
    <div key={row} className="flex">
      <LineCell line={left} numbers={[left?.oldNumber]} />
      <span className="w-px shrink-0 bg-border" />
      <LineCell line={right} numbers={[right?.newNumber]} />
    </div>
  ))
}

function LineCell({ line, numbers }: { line?: DiffLine; numbers: (number | '' | undefined)[] }) {
  if (!line) return <div className="flex-1 bg-muted/40" />
  const { sign, code } = line
  return (
    <div
      className={cn(
        'flex min-w-0 flex-1 overflow-hidden',
        sign === '+' && 'bg-vc-added/15',
        sign === '-' && 'bg-vc-deleted/15',
      )}
    >
      {numbers.map((number, side) => (
        <span key={side} className="w-10 shrink-0 pr-2 text-right text-line-number">
          {number}
        </span>
      ))}
      <span className={cn('w-5 shrink-0', sign === '+' ? 'text-added' : 'text-deleted')}>{sign.trim()}</span>
      <span className="whitespace-pre">
        <Highlight code={code} />
      </span>
    </div>
  )
}
