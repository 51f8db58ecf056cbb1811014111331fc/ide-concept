import { DIFF_SCOPES, type DiffScope } from '@/features/review/scopes'
import { Button } from '@/shared/ui/Button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from '@/shared/ui/DropdownMenu'
import { IconButton } from '@/shared/ui/IconButton'
import { CheckCheck, ChevronDown, Columns2, TextWrap, Undo2 } from 'lucide-react'

interface DiffToolbarProps {
  scope: DiffScope
  onScope: (scope: DiffScope) => void
  pending: number
  hideWhitespace: boolean
  onHideWhitespace: (hide: boolean) => void
  split: boolean
  onSplit: (split: boolean) => void
  onKeepAll: () => void
  onUndoAll: () => void
}

export function DiffToolbar({
  scope,
  onScope,
  pending,
  hideWhitespace,
  onHideWhitespace,
  split,
  onSplit,
  onKeepAll,
  onUndoAll,
}: DiffToolbarProps) {
  return (
    <div className="flex h-9 shrink-0 items-center gap-1.5 border-b border-border px-3 text-[12.5px]">
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button size="xs" variant="outline">
            {DIFF_SCOPES[scope]}
            <ChevronDown />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start">
          <DropdownMenuRadioGroup value={scope} onValueChange={(next) => onScope(next as DiffScope)}>
            {Object.entries(DIFF_SCOPES).map(([id, label]) => (
              <DropdownMenuRadioItem key={id} value={id}>
                {label}
              </DropdownMenuRadioItem>
            ))}
          </DropdownMenuRadioGroup>
        </DropdownMenuContent>
      </DropdownMenu>
      <span className="text-muted-foreground">
        3 files · <span className="text-added">+19</span> <span className="text-deleted">−4</span> ·{' '}
        {pending ? `${pending} to review` : 'All reviewed'}
      </span>
      <div className="flex-1" />
      <IconButton
        size="icon-xs"
        label={hideWhitespace ? 'Show whitespace' : 'Hide whitespace'}
        active={hideWhitespace}
        onClick={() => onHideWhitespace(!hideWhitespace)}
      >
        <TextWrap />
      </IconButton>
      <IconButton
        size="icon-xs"
        label={split ? 'Unified view' : 'Split view'}
        active={split}
        onClick={() => onSplit(!split)}
      >
        <Columns2 />
      </IconButton>
      <span className="mx-1 h-4 w-px bg-border-strong" aria-hidden="true" />
      <Button size="xs" variant="outline" onClick={onUndoAll}>
        <Undo2 />
        Undo all
      </Button>
      <Button size="xs" onClick={onKeepAll}>
        <CheckCheck />
        Keep all
      </Button>
    </div>
  )
}
