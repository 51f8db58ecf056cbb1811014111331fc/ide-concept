import { ChangeCounts } from '@/features/activity/ChangeCounts'
import { sampleFiles } from '@/features/editor/data'
import type { SearchItem } from '@/features/search/useSearchItems'
import { cn } from '@/shared/lib/cn'
import { FileIcon } from '@/shared/ui/FileIcon'

const LINES_BEFORE_MATCH = 6
const LINES_SHOWN = 18

export function ResultPreview({ item }: { item: SearchItem }) {
  if (item.path && sampleFiles[item.path]) return <FilePreview path={item.path} match={item.line} />
  return (
    <div className="flex min-w-0 flex-1 flex-col items-center justify-center gap-2 px-6 text-center">
      <span className="[&>span]:size-10 [&>span]:rounded-xl [&_svg]:!size-5">{item.icon}</span>
      <span className="text-[14px] font-medium">{item.title}</span>
      {item.subtitle && <span className="text-[12.5px] text-muted-foreground">{item.subtitle}</span>}
    </div>
  )
}

function FilePreview({ path, match }: { path: string; match?: number }) {
  const first = Math.max(0, (match ?? 0) - LINES_BEFORE_MATCH)
  return (
    <div className="flex min-w-0 flex-1 flex-col">
      <div className="flex h-9 shrink-0 items-center gap-2 border-b border-border px-3 text-[12.5px]">
        <FileIcon name={path} />
        <span className="truncate">{path}</span>
        <span className="ml-auto">
          <ChangeCounts path={path} />
        </span>
      </div>
      <pre className="min-h-0 flex-1 overflow-hidden py-2 font-mono text-[12px] leading-[19px]">
        {sampleFiles[path].slice(first, first + LINES_SHOWN).map(([code, change], offset) => {
          const line = first + offset
          const matched = line === match
          return (
            <div
              key={line}
              className={cn(
                'flex pr-3',
                matched && 'bg-primary/15',
                !matched && change === 'added' && 'bg-success/10',
              )}
            >
              <span className="w-9 shrink-0 select-none pr-3 text-right text-muted-foreground/60">
                {line + 1}
              </span>
              <span className="whitespace-pre text-foreground/90">{code || ' '}</span>
            </div>
          )
        })}
      </pre>
    </div>
  )
}
