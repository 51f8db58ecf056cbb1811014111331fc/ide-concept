import { KIND_ICON, type Item } from '@/features/agents/items'
import type { AgentsDialogState } from '@/features/agents/useAgentsDialog'
import { cn } from '@/shared/lib/cn'
import { Button } from '@/shared/ui/Button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/shared/ui/DropdownMenu'
import { IconButton } from '@/shared/ui/IconButton'
import { Switch } from '@/shared/ui/Switch'
import { Check, Ellipsis, X } from 'lucide-react'

interface ItemHeaderProps {
  dialog: AgentsDialogState
  item: Item
  onClose: () => void
}

export function ItemHeader({ dialog, item, onClose }: ItemHeaderProps) {
  const { selection, isDraft, canCreate, saveDraft, discardDraft, remove, update } = dialog
  const { kind } = selection
  const Icon = KIND_ICON[kind]
  return (
    <div className="flex h-14 shrink-0 items-center gap-2.5 border-b border-border pl-6 pr-3">
      <Icon className="size-4 shrink-0 text-info" />
      <span className={cn('min-w-0 flex-1 truncate text-[14px] font-medium', item.name && 'font-mono')}>
        {item.name || `New ${kind}`}
      </span>
      {isDraft ? (
        <>
          <Button size="sm" variant="ghost" onClick={discardDraft}>
            Discard
          </Button>
          <Button size="sm" disabled={!canCreate} onClick={saveDraft}>
            Create {kind}
          </Button>
        </>
      ) : (
        <>
          <span className="flex items-center gap-1 pr-1.5 text-[12px] text-muted-foreground">
            <Check className="size-3" />
            Saved
          </span>
          <span className="text-[12.5px] text-muted-foreground">On</span>
          <Switch
            checked={item.on}
            disabled={kind === 'skill'}
            onCheckedChange={(on) => update({ on })}
            aria-label={`Use ${item.name}`}
          />
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <IconButton label="More">
                <Ellipsis />
              </IconButton>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-40">
              <DropdownMenuItem className="text-deleted" onSelect={remove}>
                Delete {kind}
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </>
      )}
      <span className="mx-0.5 h-[18px] w-px bg-border" aria-hidden="true" />
      <IconButton label="Close" onClick={onClose}>
        <X />
      </IconButton>
    </div>
  )
}
