import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { TerminalButton } from '@/features/terminal/TerminalButton'
import { LayoutSwitch } from '@/features/title-bar/LayoutSwitch'
import { ProjectBar } from '@/features/title-bar/ProjectBar'
import { TrafficLights } from '@/features/title-bar/TrafficLights'
import { IconButton } from '@/shared/ui/IconButton'
import { Settings, Workflow } from 'lucide-react'

export function TitleBar() {
  const dispatch = useAppDispatch()
  const { screen, settingsOpen, agentsOpen } = useAppSelector((state) => state.ui)
  const projectOpen = screen === 'workspace'
  return (
    <header className="flex h-10 min-w-0 shrink-0 items-center gap-1 overflow-hidden border-b border-border bg-titlebar px-2 select-none">
      <TrafficLights />
      {projectOpen && <LayoutSwitch />}
      <div className="flex min-w-0 flex-1 justify-center px-3">{projectOpen && <ProjectBar />}</div>
      {projectOpen && <TerminalButton />}
      {projectOpen && (
        <IconButton
          label="Agents and skills"
          active={agentsOpen}
          onClick={() => dispatch(uiActions.setAgentsOpen(!agentsOpen))}
        >
          <Workflow />
        </IconButton>
      )}
      <IconButton
        label="Settings"
        active={settingsOpen}
        onClick={() => dispatch(uiActions.setSettingsOpen(!settingsOpen))}
      >
        <Settings />
      </IconButton>
    </header>
  )
}
