import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuTrigger,
} from '@/shared/ui/DropdownMenu'
import { Check, FolderOpen, FolderPlus } from 'lucide-react'
import type * as React from 'react'

export function ProjectsMenu({ children }: { children: React.ReactNode }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>{children}</DropdownMenuTrigger>
      <DropdownMenuContent align="start" className="w-64">
        <DropdownMenuLabel>Projects</DropdownMenuLabel>
        <DropdownMenuItem>
          <Check className="!text-foreground" />
          todo-app<DropdownMenuShortcut>~/code</DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuItem>
          <span className="size-4" />
          weather-app<DropdownMenuShortcut>~/code</DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuItem>
          <span className="size-4" />
          portfolio<DropdownMenuShortcut>devbox</DropdownMenuShortcut>
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem>
          <FolderOpen />
          Open folder
        </DropdownMenuItem>
        <DropdownMenuItem>
          <FolderPlus />
          Clone from GitHub
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
