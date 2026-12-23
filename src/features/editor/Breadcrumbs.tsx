import { Crumb } from '@/features/editor/Crumb'
import { parentOf } from '@/features/explorer/tree'
import { ChevronRight } from 'lucide-react'

export function Breadcrumbs({ path }: { path: string }) {
  const names = path.split('/')
  return (
    <div className="flex h-8 shrink-0 items-center gap-0.5 border-b border-border px-2 text-[12.5px]">
      <Crumb label="todo-app" folder={null} isFile={false} />
      {names.map((name, index) => {
        const isFile = index === names.length - 1
        const folder = isFile ? parentOf(path) : names.slice(0, index + 1).join('/')
        return (
          <span key={index} className="flex items-center gap-0.5">
            <ChevronRight className="size-3 text-muted-foreground/60" />
            <Crumb label={name} folder={folder} isFile={isFile} />
          </span>
        )
      })}
    </div>
  )
}
