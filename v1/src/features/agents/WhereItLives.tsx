import { useAppSelector } from '@/app/hooks'
import { AddProject } from '@/features/agents/AddProject'
import { Checkbox, Radio, Section } from '@/features/agents/fields'
import type { Item, Kind, Update } from '@/features/agents/items'
import { Button } from '@/shared/ui/Button'
import { Plus } from 'lucide-react'
import { useState } from 'react'

export function WhereItLives({ kind, item, update }: { kind: Kind; item: Item; update: Update }) {
  const projects = useAppSelector((state) => state.agents.projects)
  const [adding, setAdding] = useState(false)
  const toggle = (name: string) =>
    update({
      projects: item.projects.includes(name)
        ? item.projects.filter((project) => project !== name)
        : [...item.projects, name],
    })
  return (
    <Section title="Where it lives" hint={`Which projects can use this ${kind}`}>
      <div role="radiogroup" aria-label="Where it lives" className="flex flex-col gap-2">
        <Radio
          on={item.personal}
          title="Personal, every project"
          hint={`Only on your machine, in every project you open · ~/.config/opencode/${kind}s`}
          onClick={() => update({ personal: true })}
        />
        <Radio
          on={!item.personal}
          title="Selected projects"
          hint="Saved into each project you pick, so people on those repos get it too"
          onClick={() =>
            update({ personal: false, projects: item.projects.length ? item.projects : [projects[0].name] })
          }
        />
      </div>
      {!item.personal && (
        <div className="ml-[26px] overflow-hidden rounded-lg border border-border-strong">
          {projects.map(({ name, path }) => (
            <div key={name} className="flex h-[34px] items-center gap-2.5 border-b border-border px-3">
              <Checkbox on={item.projects.includes(name)} label={name} onClick={() => toggle(name)} />
              <span className="flex-1 text-[13px]">{name}</span>
              <span className="font-mono text-[11px] text-muted-foreground">{path}</span>
            </div>
          ))}
          <div className="flex h-[38px] items-center px-2">
            {adding ? (
              <AddProject
                onDone={(name) => {
                  setAdding(false)
                  if (name && !item.projects.includes(name)) update({ projects: [...item.projects, name] })
                }}
              />
            ) : (
              <Button size="xs" variant="subtle" onClick={() => setAdding(true)}>
                <Plus className="size-3" />
                Add project
              </Button>
            )}
          </div>
        </div>
      )}
    </Section>
  )
}
