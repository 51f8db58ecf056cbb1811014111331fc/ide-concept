import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { IconButton } from '@/shared/ui/IconButton'
import { SlidersHorizontal } from 'lucide-react'

export function SessionSettingsButton() {
  const dispatch = useAppDispatch()
  const open = useAppSelector((state) => state.ui.contextOpen)
  return (
    <IconButton
      label="Session settings"
      tooltip="Model, agent and usage"
      active={open}
      aria-expanded={open}
      onClick={() => dispatch(uiActions.toggleContext())}
    >
      <SlidersHorizontal />
    </IconButton>
  )
}
