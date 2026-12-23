import type { Skill } from '@/features/agents/types'
import { cn } from '@/shared/lib/cn'
import { ScrollText } from 'lucide-react'
import type { MouseEvent } from 'react'

interface SkillPickerProps {
  skills: Skill[]
  current: number
  onHover: (index: number) => void
  onChoose: (name: string) => void
}

export function SkillPicker({ skills, current, onHover, onChoose }: SkillPickerProps) {
  const choose = (event: MouseEvent, name: string) => {
    event.preventDefault()
    onChoose(name)
  }
  return (
    <div
      role="listbox"
      aria-label="Skills"
      className="absolute inset-x-0 bottom-[calc(100%+6px)] z-20 rounded-xl border border-border-strong bg-popover p-1 shadow-[0_16px_40px_-14px_rgba(0,0,0,.35)]"
    >
      <div className="px-2 pb-0.5 pt-1 text-[11.5px] font-medium text-muted-foreground">Skills</div>
      {skills.map(({ id, name, when }, index) => (
        <div
          key={id}
          role="option"
          aria-selected={index === current}
          onMouseDown={(event) => choose(event, name)}
          onMouseEnter={() => onHover(index)}
          className="flex h-8 cursor-pointer items-center gap-2 rounded-md px-2 aria-selected:bg-selected"
        >
          <ScrollText
            className={cn('size-3.5 shrink-0', index === current ? 'text-info' : 'text-muted-foreground')}
          />
          <span className="shrink-0 font-mono text-[12.5px]">{name}</span>
          <span className="truncate text-[12.5px] text-muted-foreground">{when}</span>
        </div>
      ))}
    </div>
  )
}
