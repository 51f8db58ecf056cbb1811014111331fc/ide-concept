import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuTrigger,
} from '@/shared/ui/DropdownMenu'
import { Check, GitPullRequest, Plus } from 'lucide-react'
import type * as React from 'react'

export function WorktreesMenu({ children }: { children: React.ReactNode }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>{children}</DropdownMenuTrigger>
      <DropdownMenuContent align="start" className="w-72">
        <DropdownMenuLabel>Worktrees</DropdownMenuLabel>
        <DropdownMenuItem>
          <Check className="!text-foreground" />
          <span className="font-mono text-[12px]">mark-done</span>
          <DropdownMenuShortcut>this</DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuItem>
          <span className="size-4" />
          <span className="font-mono text-[12px]">main</span>
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem>
          <Plus />
          New worktree
        </DropdownMenuItem>
        <DropdownMenuItem>
          <GitPullRequest />
          Worktree from pull request
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
