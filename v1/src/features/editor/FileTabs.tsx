import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { agentActivity } from '@/features/activity/data'
import { LineCounts } from '@/features/activity/LineCounts'
import { FileTab } from '@/features/editor/FileTab'
import { ItemIcon } from '@/features/editor/ItemIcon'
import { itemName } from '@/features/editor/items'
import { editorActions } from '@/features/editor/slice'
import { useEdgeFade } from '@/shared/lib/useEdgeFade'
import { useFittingCount } from '@/shared/lib/useFittingCount'
import { TabOverflow } from '@/shared/ui/TabOverflow'
import { Files } from 'lucide-react'
import { useRef, useState } from 'react'

export function FileTabs({ ids }: { ids: string[] }) {
  const dispatch = useAppDispatch()
  const active = useAppSelector((state) => state.editor.active)
  const [draggedId, setDraggedId] = useState<string | null>(null)
  const ref = useRef<HTMLDivElement>(null)
  const fit = useFittingCount(ref, ids.join('|'))
  const fade = useEdgeFade(ref)

  const dropOn = (id: string) => {
    if (draggedId) dispatch(editorActions.moveTab({ from: draggedId, to: id }))
    setDraggedId(null)
  }

  return (
    <>
      <div
        ref={ref}
        role="tablist"
        aria-label="Edited files"
        style={fade}
        className="relative flex min-w-0 flex-1 items-center gap-1.5 overflow-x-auto scrollbar-none"
      >
        {ids.map((id) => (
          <FileTab
            key={id}
            id={id}
            active={id === active}
            dragged={id === draggedId}
            onDragStart={() => setDraggedId(id)}
            onDragEnd={() => setDraggedId(null)}
            onDrop={() => dropOn(id)}
          />
        ))}
      </div>
      <TabOverflow
        noun="files"
        Icon={Files}
        items={ids.map((id) => ({
          id,
          label: itemName(id),
          lead: <ItemIcon id={id} />,
          meta: agentActivity[id]?.kind === 'changed' && (
            <span className="flex items-center gap-1 text-[11px] leading-4 tabular-nums">
              <LineCounts add={agentActivity[id].add} del={agentActivity[id].del} />
            </span>
          ),
        }))}
        hidden={ids.length - fit}
        activeId={active}
        onSelect={(id) => dispatch(editorActions.activate(id))}
        onMove={(move) => dispatch(editorActions.moveTab(move))}
      />
    </>
  )
}
