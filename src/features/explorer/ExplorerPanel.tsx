import { ExplorerHeader } from '@/features/explorer/ExplorerHeader'
import { FileTree } from '@/features/explorer/FileTree'

export function ExplorerPanel() {
  return (
    <div className="flex h-full flex-col bg-panel">
      <ExplorerHeader />
      <div className="min-h-0 flex-1 overflow-auto pb-14 scrollbar-thin">
        <FileTree />
      </div>
    </div>
  )
}
