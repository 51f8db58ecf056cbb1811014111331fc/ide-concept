import { cn } from '@/shared/lib/cn'
import { Button } from '@/shared/ui/Button'
import { FileIcon } from '@/shared/ui/FileIcon'
import { Check, Eye, Undo2 } from 'lucide-react'

interface DiffFileHeaderProps {
  pending: number
  total: number
  restored: boolean
  viewed: boolean
  onViewed: (viewed: boolean) => void
  onKeep: () => void
  onUndo: () => void
}

export function DiffFileHeader({
  pending,
  total,
  restored,
  viewed,
  onViewed,
  onKeep,
  onUndo,
}: DiffFileHeaderProps) {
  const reviewed = restored ? 'File restored' : 'Reviewed'
  return (
    <div
      className={cn(
        'flex h-9 items-center gap-2 bg-panel pl-3 pr-1.5 font-mono text-[12.5px]',
        !viewed && 'border-b border-border',
      )}
    >
      <FileIcon name="todos.ts" />
      <span className="shrink-0">src/todos.ts</span>
      <span className="text-added">+8</span>
      <span className="text-deleted">−3</span>
      <div className="min-w-0 flex-1" />
      <span className="truncate whitespace-nowrap font-sans text-[12px] text-muted-foreground">
        {pending ? `${pending} of ${total} to review` : reviewed}
      </span>
      <Button size="xs" variant="ghost" className="font-sans" onClick={onUndo}>
        <Undo2 />
        Undo file
      </Button>
      <Button size="xs" variant="outline" className="bg-card font-sans" onClick={onKeep}>
        <Check />
        Keep file
      </Button>
      <Button
        size="xs"
        variant="ghost"
        aria-pressed={viewed}
        className={cn('font-sans', viewed && 'text-success')}
        onClick={() => onViewed(!viewed)}
      >
        {viewed ? <Check /> : <Eye />}
        Viewed
      </Button>
    </div>
  )
}
