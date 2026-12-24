import { useAppDispatch } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { AgentSettings, AppearanceSettings, ModelSettings } from '@/features/settings/sections'
import { SearchQuery } from '@/features/settings/SettingRow'
import { SettingsNav } from '@/features/settings/SettingsNav'
import { trackPointer } from '@/shared/lib/trackPointer'
import { useEffect, useRef, useState, type PointerEvent } from 'react'

const SIZE = { width: 780, height: 580 }
const EDGE = 16

const centered = () => ({
  left: Math.max(EDGE, (window.innerWidth - SIZE.width) / 2),
  top: Math.max(EDGE, (window.innerHeight - SIZE.height) / 2),
})

export function SettingsWindow() {
  const dispatch = useAppDispatch()
  const [query, setQuery] = useState('')
  const [position, setPosition] = useState(centered)
  const contentRef = useRef<HTMLElement>(null)
  const close = () => dispatch(uiActions.setSettingsOpen(false))

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => event.key === 'Escape' && close()
    document.addEventListener('keydown', onKeyDown)
    return () => document.removeEventListener('keydown', onKeyDown)
  }, [])

  const startDrag = (event: PointerEvent) => {
    if ((event.target as HTMLElement).closest('button, input')) return
    const offset = { left: event.clientX - position.left, top: event.clientY - position.top }
    trackPointer((moved) =>
      setPosition({ left: moved.clientX - offset.left, top: Math.max(0, moved.clientY - offset.top) }),
    )
  }

  const scrollTo = (section: string) =>
    contentRef.current
      ?.querySelector(`[aria-label="${section}"]`)
      ?.scrollIntoView({ behavior: 'smooth', block: 'start' })

  return (
    <div
      role="dialog"
      aria-label="Settings"
      className="fixed z-50 flex h-[min(580px,calc(100vh-32px))] w-[min(780px,calc(100vw-32px))] overflow-hidden rounded-[12px] border border-border-strong bg-background text-foreground shadow-[0_24px_70px_-12px_rgba(0,0,0,.55),0_2px_8px_rgba(0,0,0,.2)]"
      style={position}
    >
      <SettingsNav
        query={query}
        onQuery={setQuery}
        onSection={scrollTo}
        onDragStart={startDrag}
        onClose={close}
      />
      <main ref={contentRef} className="min-w-0 flex-1 overflow-y-auto px-7 pb-16 scrollbar-thin">
        <SearchQuery value={query}>
          <div className="max-w-[640px] [&:not(:has([data-setting-row]))>p]:block">
            <p className="m-0 hidden pt-5 text-[13px] text-muted-foreground">No settings match “{query}”.</p>
            <AppearanceSettings />
            <ModelSettings />
            <AgentSettings />
          </div>
        </SearchQuery>
      </main>
    </div>
  )
}
