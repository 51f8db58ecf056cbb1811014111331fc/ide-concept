import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { uiActions, type Layout } from '@/app/uiSlice'
import { Segmented } from '@/shared/ui/Segmented'
import { CodeXml, Columns2, MessageSquare } from 'lucide-react'

const LAYOUTS = [
  { id: 'code', label: 'Code layout', Icon: CodeXml },
  { id: 'split', label: 'Split layout', Icon: Columns2 },
  { id: 'chat', label: 'Chat layout', Icon: MessageSquare },
]

const WAITING = { note: 'waiting for approval', dot: 'bg-warning' }
const RUNNING = { note: 'running', dot: 'bg-primary animate-pulse' }

export function LayoutSwitch() {
  const dispatch = useAppDispatch()
  const layout = useAppSelector((state) => state.ui.layout)
  const { permission, running } = useAppSelector((state) => state.session)
  const status = permission ? running && RUNNING : WAITING

  const options = LAYOUTS.map((option) => {
    if (option.id !== 'chat' || layout !== 'code' || !status) return option
    return { ...option, label: `${option.label}, the agent is ${status.note}`, dot: status.dot }
  })

  return (
    <Segmented
      label="Layout"
      options={options}
      value={layout}
      onChange={(id) => dispatch(uiActions.setLayout(id as Layout))}
    />
  )
}
