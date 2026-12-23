import { ChatColumn } from '@/app/ChatColumn'
import { useAppSelector } from '@/app/hooks'
import { Workspace } from '@/app/Workspace'
import { ResizableHandle, ResizablePanel, ResizablePanelGroup } from '@/shared/ui/Resizable'

export function Layout() {
  const layout = useAppSelector((state) => state.ui.layout)
  return (
    <div className="min-h-0 flex-1">
      {layout === 'code' && <Workspace />}
      {layout === 'chat' && <ChatColumn />}
      {layout === 'split' && (
        <ResizablePanelGroup direction="horizontal">
          <ResizablePanel id="workspace" order={1} defaultSize={62} minSize={28}>
            <Workspace />
          </ResizablePanel>
          <ResizableHandle />
          <ResizablePanel id="chat" order={2} defaultSize={38} minSize={30}>
            <ChatColumn />
          </ResizablePanel>
        </ResizablePanelGroup>
      )}
    </div>
  )
}
