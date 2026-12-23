import { useAppSelector } from '@/app/hooks'
import { Breadcrumbs } from '@/features/editor/Breadcrumbs'
import { CodeView } from '@/features/editor/CodeView'
import { EditorNav } from '@/features/editor/EditorNav'
import { DiffView } from '@/features/review/DiffView'

export function EditorArea() {
  const { tabs, active } = useAppSelector((state) => state.editor)
  const tab = tabs.find(({ id }) => id === active)
  return (
    <div className="flex h-full flex-col bg-background">
      <EditorNav />
      {tab?.kind === 'file' && <Breadcrumbs path={tab.id} />}
      <div className="relative flex min-h-0 flex-1 flex-col">
        {!tab && (
          <div className="flex flex-1 items-center justify-center text-[13px] text-muted-foreground">
            No open files. Go back to Files to open one.
          </div>
        )}
        {tab?.kind === 'file' && <CodeView path={tab.id} />}
        {tab?.kind === 'changes' && <DiffView />}
      </div>
    </div>
  )
}
