import { cn } from '@/shared/lib/cn'
import { Search } from 'lucide-react'
import { useState, type PointerEventHandler } from 'react'

const SECTIONS = ['Appearance', 'Models', 'Agents and permissions']

interface SettingsNavProps {
  query: string
  onQuery: (query: string) => void
  onSection: (section: string) => void
  onDragStart: PointerEventHandler
  onClose: () => void
}

export function SettingsNav({ query, onQuery, onSection, onDragStart, onClose }: SettingsNavProps) {
  const [active, setActive] = useState(SECTIONS[0])
  const open = (section: string) => {
    setActive(section)
    onSection(section)
  }
  return (
    <nav
      aria-label="Settings sections"
      onPointerDown={onDragStart}
      className="flex w-[200px] shrink-0 flex-col gap-0.5 border-r border-border bg-panel px-2 py-3 select-none"
    >
      <div className="mb-2 flex h-5 items-center gap-2 px-1.5">
        <button
          aria-label="Close settings"
          onClick={onClose}
          className="size-3 cursor-pointer rounded-full bg-[#ff5f57]"
        />
        <span aria-hidden="true" className="size-3 rounded-full bg-border-strong" />
        <span aria-hidden="true" className="size-3 rounded-full bg-border-strong" />
      </div>
      <label className="mb-2 flex h-[30px] items-center gap-2 rounded-lg border border-border-strong bg-background px-2.5 text-muted-foreground focus-within:border-ring">
        <Search className="size-3.5 shrink-0" />
        <input
          value={query}
          onChange={(event) => onQuery(event.target.value)}
          aria-label="Search settings"
          placeholder="Search settings"
          className="min-w-0 flex-1 bg-transparent text-[13px] text-foreground outline-none placeholder:text-muted-foreground"
        />
      </label>
      {SECTIONS.map((section) => (
        <button
          key={section}
          aria-current={active === section ? 'page' : undefined}
          onClick={() => open(section)}
          className={cn(
            'flex h-[30px] cursor-pointer items-center rounded-md px-2.5 text-left text-[13px] text-muted-foreground hover:bg-accent hover:text-foreground',
            active === section && 'bg-selected font-medium text-foreground hover:bg-selected',
          )}
        >
          {section}
        </button>
      ))}
    </nav>
  )
}
