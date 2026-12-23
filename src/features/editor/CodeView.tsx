import { useAppSelector } from '@/app/hooks'
import { sampleFiles } from '@/features/editor/data'
import { cn } from '@/shared/lib/cn'
import { Highlight } from '@/shared/ui/Highlight'

const LINE_GAP = 8

export function CodeView({ path }: { path: string }) {
  const { fontSize, lineNumbers } = useAppSelector((state) => state.ui)
  return (
    <div
      className="min-h-0 flex-1 overflow-auto py-1.5 font-mono scrollbar-thin"
      style={{ fontSize, lineHeight: `${fontSize + LINE_GAP}px` }}
    >
      {sampleFiles[path].map(([code, change], index) => (
        <div key={index} className={cn('flex', change === 'current' && 'bg-accent/70')}>
          <span
            className={cn(
              'ml-1 w-[3px] shrink-0',
              (change === 'added' || change === 'current') && 'bg-vc-added',
              change === 'modified' && 'bg-vc-modified',
            )}
          />
          <span
            className={cn(
              'shrink-0 select-none pr-3 text-right text-[12px]',
              lineNumbers && 'w-10',
              change === 'current' ? 'text-foreground' : 'text-line-number',
            )}
          >
            {lineNumbers && index + 1}
          </span>
          <span className="whitespace-pre pr-6">
            <Highlight code={code} />
          </span>
        </div>
      ))}
    </div>
  )
}
