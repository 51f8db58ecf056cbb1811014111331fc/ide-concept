import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { SessionActions } from '@/features/chat/SessionActions'
import { SessionSettingsButton } from '@/features/chat/SessionSettingsButton'
import { SessionTab } from '@/features/chat/SessionTab'
import { sessionActions } from '@/features/chat/slice'
import { statusDot } from '@/features/chat/statusDot'
import { cn } from '@/shared/lib/cn'
import { useEdgeFade } from '@/shared/lib/useEdgeFade'
import { useFittingCount } from '@/shared/lib/useFittingCount'
import { IconButton } from '@/shared/ui/IconButton'
import { Logo } from '@/shared/ui/Logo'
import { TabOverflow } from '@/shared/ui/TabOverflow'
import { MessagesSquare, Plus } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'

export function SessionBar() {
  const dispatch = useAppDispatch()
  const { list, activeId } = useAppSelector((state) => state.session)
  const [renamingId, setRenamingId] = useState<string | null>(null)
  const [draggedId, setDraggedId] = useState<string | null>(null)
  const ref = useRef<HTMLDivElement>(null)
  const fit = useFittingCount(ref, list.map((session) => session.id + session.title).join('|'))
  const fade = useEdgeFade(ref)

  useEffect(() => {
    ref.current
      ?.querySelector('[aria-selected=true]')
      ?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  }, [activeId])

  const dropOn = (id: string) => {
    if (draggedId) dispatch(sessionActions.moveSession({ from: draggedId, to: id }))
    setDraggedId(null)
  }

  return (
    <div className="shrink-0 border-b border-border bg-panel">
      <div className="flex h-10 min-w-0 items-center gap-1 px-2">
        <div
          ref={ref}
          role="tablist"
          aria-label="Sessions"
          style={fade}
          className="relative flex min-w-0 flex-1 items-center gap-1.5 overflow-x-auto scrollbar-none"
        >
          {list.map((session) => (
            <SessionTab
              key={session.id}
              session={session}
              active={session.id === activeId}
              dragged={session.id === draggedId}
              renaming={session.id === renamingId}
              onRename={(on) => setRenamingId(on ? session.id : null)}
              onDragStart={() => setDraggedId(session.id)}
              onDragEnd={() => setDraggedId(null)}
              onDrop={() => dropOn(session.id)}
            />
          ))}
        </div>
        <IconButton label="New session" onClick={() => dispatch(sessionActions.newSession())}>
          <Plus />
        </IconButton>
        <TabOverflow
          noun="agents"
          Icon={MessagesSquare}
          items={list.map(({ id, title, status, empty }) => ({
            id,
            label: title,
            lead: empty ? (
              <Logo size={14} className="shrink-0 text-primary" />
            ) : (
              <span className={cn('mx-[3px] size-2 shrink-0 rounded-full', statusDot[status])} />
            ),
            meta: (status === 'running' || status === 'waiting') && (
              <span className="text-[11px] text-muted-foreground">{status}</span>
            ),
          }))}
          hidden={list.length - fit}
          activeId={activeId}
          onSelect={(id) => dispatch(sessionActions.selectSession(id))}
          onMove={(move) => dispatch(sessionActions.moveSession(move))}
        />
        <span className="mx-1 h-4 w-px shrink-0 bg-border-strong" aria-hidden="true" />
        <SessionSettingsButton />
        <SessionActions onRename={() => setRenamingId(activeId)} />
      </div>
    </div>
  )
}
