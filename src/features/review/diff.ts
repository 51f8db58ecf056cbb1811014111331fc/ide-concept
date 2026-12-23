import { sampleDiff } from '@/features/review/data'

export interface DiffLine {
  index: number
  oldNumber: number | ''
  newNumber: number | ''
  sign: ' ' | '+' | '-'
  code: string
}

export type HunkState = 'pending' | 'kept' | 'undone'

export type Hunk = { id: number; changed: boolean; lines: DiffLine[] }

export type SplitRow = { left?: DiffLine; right?: DiffLine }

export const DIFF_LINES: DiffLine[] = sampleDiff.map(([oldNumber, newNumber, sign, code], index) => ({
  index,
  oldNumber,
  newNumber,
  sign,
  code,
}))

export const isWhitespaceOnly = ({ sign, code }: DiffLine) => sign !== ' ' && code.trim() === ''

export function splitRows(lines: DiffLine[]): SplitRow[] {
  const removed = lines.filter(({ sign }) => sign === '-')
  const added = lines.filter(({ sign }) => sign === '+')
  if (!removed.length && !added.length) return lines.map((line) => ({ left: line, right: line }))
  const height = Math.max(removed.length, added.length)
  return Array.from({ length: height }, (_, row) => ({ left: removed[row], right: added[row] }))
}

export function hunksOf(lines: DiffLine[]): Hunk[] {
  const hunks: Hunk[] = []
  for (const line of lines) {
    const changed = line.sign !== ' '
    const last = hunks.at(-1)
    if (last?.changed === changed) last.lines.push(line)
    else hunks.push({ id: hunks.length, changed, lines: [line] })
  }
  return hunks
}
