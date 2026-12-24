import { Field, FIELD_CLASS, Section } from '@/features/agents/fields'
import { type Item, type Kind, slug, type Update } from '@/features/agents/items'
import { SkillsSection } from '@/features/agents/SkillsSection'
import type { Access, Agent, Thinking } from '@/features/agents/types'
import { WhereItLives } from '@/features/agents/WhereItLives'
import { MODELS } from '@/features/chat/options'
import { capitalize } from '@/shared/lib/capitalize'
import { cn } from '@/shared/lib/cn'
import { Button } from '@/shared/ui/Button'
import { Segmented } from '@/shared/ui/Segmented'
import { Select } from '@/shared/ui/Select'
import { Switch } from '@/shared/ui/Switch'
import { Textarea } from '@/shared/ui/Textarea'
import { Brain } from 'lucide-react'

const THINKING: Thinking[] = ['low', 'medium', 'high']

const ACCESS: Access[] = ['Ask first', 'Allow', 'Never']

interface ItemFormProps {
  kind: Kind
  item: Item
  update: Update
  taken: boolean
  isDraft: boolean
}

export function ItemForm({ kind, item, update, taken, isDraft }: ItemFormProps) {
  return (
    <div className="min-h-0 flex-1 overflow-y-auto scrollbar-thin">
      <Section title="General" hint="What it is called and when it gets picked">
        <Field
          label="Name"
          hint={
            taken
              ? `Another ${kind} is already called ${item.name}`
              : `You call it with /${item.name || 'name'}`
          }
          error={taken}
        >
          <input
            autoFocus={isDraft}
            value={item.name}
            onChange={(event) => update({ name: slug(event.target.value) })}
            placeholder={`my-${kind}`}
            className={cn(FIELD_CLASS, 'h-[30px] font-mono placeholder:text-muted-foreground')}
          />
        </Field>
        <Field label="When to use" hint="Requests are matched against this line">
          <input
            value={item.when}
            onChange={(event) => update({ when: event.target.value })}
            className={cn(FIELD_CLASS, 'h-[30px]')}
          />
        </Field>
      </Section>
      <Section
        title="Instructions"
        hint={`How the ${kind} works, in plain words. Sent at the start of every run`}
      >
        <Textarea
          aria-label="Instructions"
          value={item.instructions}
          onChange={(event) => update({ instructions: event.target.value })}
          rows={5}
          className={cn(FIELD_CLASS, 'py-2 font-mono text-[12px] leading-[19px]')}
        />
      </Section>
      {'model' in item && (
        <>
          <SkillsSection agent={item} update={update} />
          <ModelSection agent={item} update={update} />
        </>
      )}
      <WhereItLives kind={kind} item={item} update={update} />
      {'model' in item && <MemorySection name={item.name} />}
    </div>
  )
}

function ModelSection({ agent, update }: { agent: Agent; update: Update }) {
  return (
    <Section title="Model" hint="Which model runs it and what it may do without asking">
      <div className="grid grid-cols-2 gap-x-4 gap-y-4">
        <Field label="Model">
          <Select
            value={agent.model}
            options={MODELS}
            onChange={(model) => update({ model })}
            width="w-full"
          />
        </Field>
        <div className="flex flex-col gap-1.5">
          <span className="text-[12.5px] font-medium">Thinking</span>
          <div className="flex h-[30px] w-fit items-center">
            <Segmented
              text
              label="Thinking"
              options={THINKING.map((id) => ({ id, label: capitalize(id), disabled: true }))}
              value={null}
              onChange={(thinking) => update({ thinking: thinking as Thinking })}
            />
          </div>
        </div>
        <Field label="Can change files">
          <Select
            value={agent.canEdit}
            options={ACCESS}
            onChange={(access) => update({ canEdit: access as Access })}
            width="w-full"
          />
        </Field>
        <Field label="Can run commands">
          <Select
            value={agent.canRun}
            options={ACCESS}
            onChange={(access) => update({ canRun: access as Access })}
            width="w-full"
          />
        </Field>
      </div>
    </Section>
  )
}

function MemorySection({ name }: { name: string }) {
  return (
    <Section title="Memory" hint={`Notes ${name} keeps between sessions`}>
      <div className="flex items-center gap-3">
        <Brain className="size-4 shrink-0 text-muted-foreground" />
        <div className="flex min-w-0 flex-1 flex-col">
          <span className="text-[13px]">0 memories</span>
          <span className="truncate text-[12px] text-muted-foreground">Nothing learned yet</span>
        </div>
        <span className="text-[12.5px] text-muted-foreground">Learn from sessions</span>
        <Switch checked={false} disabled aria-label="Learn from sessions" />
        <Button size="sm" variant="outline" disabled>
          Manage
        </Button>
      </div>
    </Section>
  )
}
