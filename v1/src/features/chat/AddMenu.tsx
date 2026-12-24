import { Button } from '@/shared/ui/Button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuTrigger,
} from '@/shared/ui/DropdownMenu'
import { FileText, GitPullRequest, Image, Plus, ScrollText, SquareTerminal } from 'lucide-react'

export function AddMenu({ onSkill }: { onSkill: () => void }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          size="icon-sm"
          variant="ghost"
          aria-label="Add to message"
          className="shrink-0 text-foreground [&_svg]:size-5"
        >
          <Plus />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" side="top" className="w-56">
        <DropdownMenuLabel>Add to message</DropdownMenuLabel>
        <DropdownMenuItem>
          <FileText />
          Files or folders
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={onSkill}>
          <ScrollText />
          Skill
        </DropdownMenuItem>
        <DropdownMenuItem>
          <SquareTerminal />
          Command
        </DropdownMenuItem>
        <DropdownMenuItem>
          <Image />
          Image or screenshot
        </DropdownMenuItem>
        <DropdownMenuItem>
          <GitPullRequest />
          Issue or pull request
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
