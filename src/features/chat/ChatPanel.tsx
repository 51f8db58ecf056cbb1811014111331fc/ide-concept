import { useAppSelector } from '@/app/hooks'
import { EmptyState, ModelGoneState, StartingState } from '@/features/chat/ChatStates'
import { Composer } from '@/features/chat/Composer'
import { ExampleChat } from '@/features/chat/ExampleChat'
import { MessageLog } from '@/features/chat/MessageLog'
import { activeSession, isRunning } from '@/features/chat/selectors'
import { SessionSettings } from '@/features/chat/SessionSettings'
import { Thinking } from '@/features/chat/Thinking'
import { ArrowDown } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'

export function ChatPanel() {
  const session = useAppSelector(activeSession)
  const running = useAppSelector((state) => isRunning(state) && state.ui.modelStatus === 'ok')
  const scrollRef = useRef<HTMLDivElement>(null)
  const endRef = useRef<HTMLDivElement>(null)
  const [atEnd, setAtEnd] = useState(true)

  useEffect(() => {
    if (!endRef.current) return
    const observer = new IntersectionObserver(([entry]) => setAtEnd(entry.isIntersecting), {
      root: scrollRef.current,
    })
    observer.observe(endRef.current)
    return () => observer.disconnect()
  }, [session?.empty, session?.log])

  const jumpToLatest = () => endRef.current?.scrollIntoView({ behavior: 'smooth', block: 'end' })

  return (
    <div className="relative flex h-full flex-col bg-background">
      <div className="relative min-h-0 flex-1">
        <div ref={scrollRef} className="h-full overflow-auto scrollbar-thin">
          <ChatContent running={running} />
          <div ref={endRef} aria-hidden="true" className="h-px" />
        </div>
        {running && !atEnd && (
          <div className="pointer-events-none absolute inset-x-0 bottom-3 flex justify-center">
            <button
              onClick={jumpToLatest}
              aria-label="The agent is still working. Jump to latest"
              className="pointer-events-auto flex h-9 cursor-pointer items-center gap-2.5 rounded-full border border-border-strong bg-card pl-3.5 pr-1.5 shadow-lg hover:bg-accent"
            >
              <Thinking />
              <span className="flex size-6 items-center justify-center rounded-full bg-muted text-muted-foreground">
                <ArrowDown className="size-3.5" />
              </span>
            </button>
          </div>
        )}
        <SessionSettings />
      </div>
      <Composer />
    </div>
  )
}

function ChatContent({ running }: { running: boolean }) {
  const session = useAppSelector(activeSession)
  const { connection, modelStatus } = useAppSelector((state) => state.ui)
  if (connection === 'starting') return <StartingState />
  if (modelStatus === 'gone') return <ModelGoneState />
  if (session?.empty) return <EmptyState />
  if (session?.log)
    return (
      <MessageLog
        key={session.id}
        log={session.log}
        running={running}
        thinking={running && session.thinkingTicks !== undefined}
      />
    )
  return <ExampleChat />
}
