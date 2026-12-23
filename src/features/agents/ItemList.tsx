import { AddProject } from '@/features/agents/AddProject'
import { FilterMenu } from '@/features/agents/FilterMenu'
import { ItemRow } from '@/features/agents/ItemRow'
import { matchesQuery, type Kind } from '@/features/agents/items'
import type { AgentsDialogState } from '@/features/agents/useAgentsDialog'
import { useEdgeFade } from '@/shared/lib/useEdgeFade'
import { IconButton } from '@/shared/ui/IconButton'
import { Plus, Search, X } from 'lucide-react'
import { useRef, useState } from 'react'

interface ItemListProps {
  dialog: AgentsDialogState
  query: string | null
  onQuery: (query: string | null) => void
}

export function ItemList({ dialog, query, onQuery }: ItemListProps) {
  const { shown, filter, setFilter, draft } = dialog
  const [addingProject, setAddingProject] = useState(false)
  const ref = useRef<HTMLDivElement>(null)
  const text = query?.trim().toLowerCase() ?? ''
  const agents = shown('agent').filter((item) => matchesQuery(item, text))
  const skills = shown('skill').filter((item) => matchesQuery(item, text))
  const fade = useEdgeFade(ref, 'y', `${agents.length}:${skills.length}:${filter}:${!!draft}`)

  const finishAddingProject = (name: string | null) => {
    setAddingProject(false)
    if (name) setFilter(name)
  }

  return (
    <aside
      aria-label="Agents and skills list"
      className="flex w-[280px] shrink-0 flex-col border-r border-border bg-panel"
    >
      <div className="flex h-14 shrink-0 items-center gap-1 border-b border-border pl-4 pr-2.5">
        {query === null ? (
          <>
            <span className="flex-1 truncate text-[14px] font-medium">Agents and skills</span>
            <IconButton label="Search" onClick={() => onQuery('')}>
              <Search />
            </IconButton>
            <FilterMenu filter={filter} onFilter={setFilter} onAddProject={() => setAddingProject(true)} />
          </>
        ) : (
          <>
            <label className="flex h-[30px] min-w-0 flex-1 items-center gap-2 rounded-lg border border-ring bg-background px-2.5 text-muted-foreground">
              <Search className="size-3.5 shrink-0" />
              <input
                autoFocus
                value={query}
                onChange={(event) => onQuery(event.target.value)}
                aria-label="Search agents and skills"
                placeholder="Search"
                className="min-w-0 flex-1 bg-transparent text-[13px] text-foreground outline-none placeholder:text-muted-foreground"
              />
            </label>
            <IconButton label="Close search" onClick={() => onQuery(null)}>
              <X />
            </IconButton>
          </>
        )}
      </div>
      {addingProject && (
        <div className="px-3 pt-3">
          <AddProject onDone={finishAddingProject} />
        </div>
      )}
      <div ref={ref} style={fade} className="min-h-0 flex-1 overflow-y-auto px-1.5 pb-3 scrollbar-thin">
        <ItemGroup title="Agents" kind="agent" items={agents} dialog={dialog} searching={!!text} />
        <div className="mx-1.5 mt-2.5 border-t border-border" />
        <ItemGroup title="Skills" kind="skill" items={skills} dialog={dialog} searching={!!text} />
      </div>
    </aside>
  )
}

interface ItemGroupProps {
  title: string
  kind: Kind
  items: ReturnType<AgentsDialogState['shown']>
  dialog: AgentsDialogState
  searching: boolean
}

function ItemGroup({ title, kind, items, dialog, searching }: ItemGroupProps) {
  const { selection, draft, isDraft, select, startDraft } = dialog
  const ownDraft = draft?.kind === kind ? draft.item : null
  return (
    <div>
      <div className="flex items-center pb-1 pl-3 pr-1.5 pt-3">
        <span className="flex-1 text-[12px] font-semibold text-muted-foreground">{title}</span>
        <IconButton size="icon-xs" label={`New ${kind}`} onClick={() => startDraft(kind)}>
          <Plus className="size-3.5" />
        </IconButton>
      </div>
      {ownDraft && (
        <ItemRow
          kind={kind}
          item={ownDraft}
          draft
          on={isDraft}
          onClick={() => select({ kind, id: ownDraft.id })}
        />
      )}
      {items.map((item) => (
        <ItemRow
          key={item.id}
          kind={kind}
          item={item}
          on={selection.kind === kind && selection.id === item.id}
          onClick={() => select({ kind, id: item.id })}
        />
      ))}
      {items.length === 0 && !ownDraft && (
        <p className="m-0 px-3 py-2 text-[12.5px] text-muted-foreground">
          {searching ? 'Nothing matches' : `No ${title.toLowerCase()} here`}
        </p>
      )}
    </div>
  )
}
