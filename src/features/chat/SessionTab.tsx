import { useAppDispatch } from '@/app/hooks'
import type { SessionItem } from '@/features/chat/data'
import { sessionActions } from '@/features/chat/slice'
import { statusDot } from '@/features/chat/statusDot'
import { cn } from '@/shared/lib/cn'
import { Logo } from '@/shared/ui/Logo'
import { Tab, TabCloseButton, TabGrip } from '@/shared/ui/Tab'
import type { KeyboardEvent, MouseEvent } from 'react'

interface SessionTabProps {
  session: SessionItem
  active: boolean
  dragged: boolean
  renaming: boolean
  onRename: (on: boolean) => void
  onDragStart: () => void
  onDragEnd: () => void
  onDrop: () => void
}

export function SessionTab({ session, active, dragged, renaming, onRename, ...drag }: SessionTabProps) {
  const dispatch = useAppDispatch()
  const { id, title, status, empty } = session

  const saveTitle = (value: string) => {
    dispatch(sessionActions.renameSession({ id, title: value }))
    onRename(false)
  }
  const onTitleKey = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter') saveTitle(event.currentTarget.value)
    if (event.key === 'Escape') onRename(false)
  }
  const close = (event: MouseEvent) => {
    event.stopPropagation()
    dispatch(sessionActions.closeSession(id))
  }

  return (
    <Tab
      active={active}
      dragged={dragged}
      draggable={!renaming}
      onClick={() => dispatch(sessionActions.selectSession(id))}
      onDoubleClick={() => onRename(true)}
      className="max-w-[13rem]"
      {...drag}
    >
      <TabGrip className="size-4">
        {empty ? (
          <Logo size={16} className="shrink-0 text-primary" />
        ) : (
          <span
            title={status}
            className={cn(
              'size-2 shrink-0 rounded-full',
              statusDot[status],
              status === 'running' && 'animate-pulse',
            )}
          />
        )}
      </TabGrip>
      {renaming ? (
        <input
          autoFocus
          defaultValue={title}
          aria-label="Session name"
          onClick={(event) => event.stopPropagation()}
          onFocus={(event) => event.currentTarget.select()}
          onBlur={(event) => saveTitle(event.currentTarget.value)}
          onKeyDown={onTitleKey}
          className="w-32 min-w-0 bg-transparent outline-none"
        />
      ) : (
        <span className="truncate">{title}</span>
      )}
      <TabCloseButton label={`Close ${title}`} visible={active} onClick={close} />
    </Tab>
  )
}
