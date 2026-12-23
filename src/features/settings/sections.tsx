import { useAppDispatch, useAppSelector } from '@/app/hooks'
import type { Theme } from '@/app/demoState'
import { uiActions } from '@/app/uiSlice'
import { AGENTS, MODELS, REASONING } from '@/features/chat/options'
import { SettingRow } from '@/features/settings/SettingRow'
import { capitalize } from '@/shared/lib/capitalize'
import { Segmented } from '@/shared/ui/Segmented'
import { Select } from '@/shared/ui/Select'
import { Switch } from '@/shared/ui/Switch'
import { useState, type ReactNode } from 'react'

const THEMES: Theme[] = ['light', 'dark', 'system']
const FONT_SIZES = ['12 px', '13 px', '14 px', '15 px']

const textOptions = (ids: readonly string[]) => ids.map((id) => ({ id, label: capitalize(id) }))

function Section({ title, hint, children }: { title: string; hint?: string; children: ReactNode }) {
  return (
    <section aria-label={title} className="scroll-mt-4 pt-5 [&:not(:has([data-setting-row]))]:hidden">
      <h2 className="m-0 text-[15px] font-semibold">{title}</h2>
      {hint && <p className="m-0 mt-0.5 text-[12.5px] text-muted-foreground">{hint}</p>}
      <div className="pt-1">{children}</div>
    </section>
  )
}

export function AppearanceSettings() {
  const dispatch = useAppDispatch()
  const { theme, fontSize, lineNumbers } = useAppSelector((state) => state.ui)
  return (
    <Section title="Appearance" hint="How the app looks on this computer">
      <SettingRow label="Theme">
        <Segmented
          text
          label="Theme"
          options={textOptions(THEMES)}
          value={theme}
          onChange={(next) => dispatch(uiActions.setTheme(next as Theme))}
        />
      </SettingRow>
      <SettingRow label="Code font size">
        <Select
          value={`${fontSize} px`}
          options={FONT_SIZES}
          onChange={(size) => dispatch(uiActions.setFontSize(parseInt(size)))}
          width="w-[110px]"
        />
      </SettingRow>
      <SettingRow label="Show line numbers">
        <Switch
          checked={lineNumbers}
          onCheckedChange={(on) => dispatch(uiActions.setLineNumbers(on))}
          aria-label="Show line numbers"
        />
      </SettingRow>
    </Section>
  )
}

export function ModelSettings() {
  const [model, setModel] = useState(MODELS[0])
  const [reasoning, setReasoning] = useState('high')
  return (
    <Section title="Models">
      <SettingRow label="Default model" hint="New sessions start with this">
        <Select value={model} options={MODELS} onChange={setModel} />
      </SettingRow>
      <SettingRow label="Default reasoning">
        <Segmented
          text
          label="Default reasoning"
          options={textOptions(REASONING)}
          value={reasoning}
          onChange={setReasoning}
        />
      </SettingRow>
    </Section>
  )
}

export function AgentSettings() {
  const [agent, setAgent] = useState(AGENTS[0].name)
  return (
    <Section title="Agents and permissions">
      <SettingRow label="Default agent" hint={AGENTS.find(({ name }) => name === agent)?.hint}>
        <Segmented
          text
          label="Default agent"
          options={textOptions(AGENTS.map(({ name }) => name))}
          value={agent}
          onChange={setAgent}
        />
      </SettingRow>
    </Section>
  )
}
