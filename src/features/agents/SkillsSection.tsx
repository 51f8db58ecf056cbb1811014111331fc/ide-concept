import { useAppSelector } from '@/app/hooks'
import { Section } from '@/features/agents/fields'
import type { Update } from '@/features/agents/items'
import type { Agent } from '@/features/agents/types'
import { Button } from '@/shared/ui/Button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/shared/ui/DropdownMenu'
import { Plus, ScrollText, X } from 'lucide-react'

export function SkillsSection({ agent, update }: { agent: Agent; update: Update }) {
  const skills = useAppSelector((state) => state.skills.list)
  const rest = skills.filter(({ name }) => !agent.skills.includes(name))
  return (
    <Section title="Skills" hint="Loaded every time this agent runs">
      <div className="flex flex-wrap items-center gap-1.5">
        {agent.skills.map((name) => (
          <span
            key={name}
            className="flex h-[26px] items-center gap-1.5 rounded-md border border-border-strong pl-2 pr-1 font-mono text-[12px]"
          >
            <ScrollText className="size-3 text-muted-foreground" />
            {name}
            <button
              aria-label={`Remove ${name}`}
              onClick={() => update({ skills: agent.skills.filter((skill) => skill !== name) })}
              className="flex size-4 cursor-pointer items-center justify-center rounded text-muted-foreground hover:bg-accent hover:text-foreground"
            >
              <X className="size-3" />
            </button>
          </span>
        ))}
        {rest.length > 0 && (
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button size="xs" variant="subtle">
                <Plus className="size-3" />
                Add skill
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start" className="w-56">
              {rest.map(({ id, name }) => (
                <DropdownMenuItem key={id} onSelect={() => update({ skills: [...agent.skills, name] })}>
                  <ScrollText className="size-3.5 text-muted-foreground" />
                  <span className="font-mono text-[12.5px]">{name}</span>
                </DropdownMenuItem>
              ))}
            </DropdownMenuContent>
          </DropdownMenu>
        )}
      </div>
    </Section>
  )
}
