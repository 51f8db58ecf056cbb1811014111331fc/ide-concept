import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { Layout } from '@/app/Layout'
import { ReconnectBar } from '@/app/ReconnectBar'
import { useShortcuts } from '@/app/useShortcuts'
import { useTheme } from '@/app/useTheme'
import { AgentsDialog } from '@/features/agents/AgentsDialog'
import { sessionActions } from '@/features/chat/slice'
import { SearchPalette } from '@/features/search/SearchPalette'
import { SettingsWindow } from '@/features/settings/SettingsWindow'
import { Onboarding } from '@/features/start/Onboarding'
import { StartScreen } from '@/features/start/StartScreen'
import { TitleBar } from '@/features/title-bar/TitleBar'
import { TooltipProvider } from '@/shared/ui/Tooltip'
import { useEffect } from 'react'

const TICK_MS = 66
const TOOLTIP_DELAY_MS = 300

export function App() {
  const dispatch = useAppDispatch()
  const { searchOpen, settingsOpen, agentsOpen, screen } = useAppSelector((state) => state.ui)
  useTheme()
  useShortcuts()

  useEffect(() => {
    const timer = setInterval(() => dispatch(sessionActions.tick()), TICK_MS)
    return () => clearInterval(timer)
  }, [dispatch])

  return (
    <TooltipProvider delayDuration={TOOLTIP_DELAY_MS}>
      <div className="h-screen bg-[var(--desk)] p-4 md:p-7">
        <div className="flex h-full flex-col overflow-hidden rounded-[12px] border border-border-strong bg-background text-foreground shadow-[0_24px_70px_-18px_rgba(0,0,0,.45),0_2px_8px_rgba(0,0,0,.08)]">
          <TitleBar />
          {screen === 'start' ? (
            <StartScreen />
          ) : (
            <>
              <ReconnectBar />
              <Layout />
            </>
          )}
        </div>
      </div>
      {searchOpen && <SearchPalette />}
      {settingsOpen && <SettingsWindow />}
      {agentsOpen && <AgentsDialog />}
      <Onboarding />
    </TooltipProvider>
  )
}
