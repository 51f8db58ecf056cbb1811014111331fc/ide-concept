import { useAppSelector } from '@/app/hooks'
import type { Filter } from '@/features/agents/items'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/shared/ui/DropdownMenu'
import { IconButton } from '@/shared/ui/IconButton'
import { Check, ListFilter, Plus } from 'lucide-react'

const LABELS: Record<string, string> = { all: 'All', personal: 'Personal' }

interface FilterMenuProps {
  filter: Filter
  onFilter: (filter: Filter) => void
  onAddProject: () => void
}

export function FilterMenu({ filter, onFilter, onAddProject }: FilterMenuProps) {
  const projects = useAppSelector((state) => state.agents.projects)
  const option = (id: Filter) => (
    <DropdownMenuItem key={id} onSelect={() => onFilter(id)}>
      <span className="flex size-4 items-center justify-center">
        {filter === id && <Check className="size-3.5" />}
      </span>
      {LABELS[id] ?? id}
    </DropdownMenuItem>
  )
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <IconButton label={`Show: ${LABELS[filter] ?? filter}`} active={filter !== 'all'}>
          <ListFilter />
        </IconButton>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-48">
        {Object.keys(LABELS).map(option)}
        <DropdownMenuSeparator />
        {projects.map(({ name }) => option(name))}
        <DropdownMenuSeparator />
        <DropdownMenuItem onSelect={onAddProject}>
          <span className="flex size-4 items-center justify-center">
            <Plus className="size-3.5" />
          </span>
          Add project
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
