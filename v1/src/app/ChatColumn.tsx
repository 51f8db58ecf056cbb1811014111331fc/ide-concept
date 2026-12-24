import { ChatPanel } from '@/features/chat/ChatPanel'
import { SessionBar } from '@/features/chat/SessionBar'

export function ChatColumn() {
  return (
    <div className="flex h-full flex-col">
      <SessionBar />
      <div className="min-h-0 flex-1">
        <ChatPanel />
      </div>
    </div>
  )
}
