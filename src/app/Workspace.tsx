import { useAppSelector } from '@/app/hooks'
import { EditorArea } from '@/features/editor/EditorArea'
import { ExplorerPanel } from '@/features/explorer/ExplorerPanel'
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from '@/shared/ui/Resizable'

export function Workspace() {
  const treeOpen = useAppSelector((state) => state.ui.treeOpen)
  const layout = useAppSelector((state) => state.ui.layout)
  const treeSize = layout === 'code' ? 23 : 36
  if (!treeOpen) return <EditorArea />
  return (
    <ResizablePanelGroup direction="horizontal" className="h-full">
      <ResizablePanel id="tree" order={1} defaultSize={treeSize} minSize={20} maxSize={50}>
        <ExplorerPanel />
      </ResizablePanel>
      <ResizableHandle />
      <ResizablePanel id="file" order={2} defaultSize={100 - treeSize} minSize={30}>
        <EditorArea />
      </ResizablePanel>
    </ResizablePanelGroup>
  )
}
