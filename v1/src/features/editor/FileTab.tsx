import { useAppDispatch } from '@/app/hooks'
import { agentActivity } from '@/features/activity/data'
import { LineCounts } from '@/features/activity/LineCounts'
import { LiveDot } from '@/features/activity/LiveDot'
import { ItemIcon } from '@/features/editor/ItemIcon'
import { itemName } from '@/features/editor/items'
import { editorActions } from '@/features/editor/slice'
import { cn } from '@/shared/lib/cn'
import { Tab, TabCloseButton, TabGrip } from '@/shared/ui/Tab'
import type { MouseEvent } from 'react'

interface FileTabProps {
  id: string
  active: boolean
  dragged: boolean
  onDragStart: () => void
  onDragEnd: () => void
  onDrop: () => void
}

export function FileTab({ id, active, dragged, ...drag }: FileTabProps) {
  const dispatch = useAppDispatch()
  const activity = agentActivity[id]

  const close = (event: MouseEvent) => {
    event.stopPropagation()
    dispatch(editorActions.closeTab(id))
  }

  return (
    <Tab active={active} dragged={dragged} onClick={() => dispatch(editorActions.activate(id))} {...drag}>
      <TabGrip className="size-3.5">
        <ItemIcon id={id} />
      </TabGrip>
      <span>{itemName(id)}</span>
      {activity?.kind === 'changed' && (
        <span
          className={cn(
            'flex h-[18px] items-center gap-1.5 rounded px-1.5 text-[11px] leading-4 font-medium tabular-nums',
            active ? 'bg-background/60' : 'bg-muted',
          )}
        >
          {activity.live && <LiveDot />}
          <LineCounts add={activity.add} del={activity.del} />
        </span>
      )}
      <TabCloseButton label={`Close ${itemName(id)}`} visible={active} onClick={close} />
    </Tab>
  )
}
