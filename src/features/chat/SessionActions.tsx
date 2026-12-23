import { Button } from '@/shared/ui/Button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/shared/ui/DropdownMenu'
import { Tooltip, TooltipContent, TooltipTrigger } from '@/shared/ui/Tooltip'
import { Archive, Download, Ellipsis, Pencil } from 'lucide-react'
import { useRef } from 'react'

export function SessionActions({ onRename }: { onRename: () => void }) {
  const rename = useRef(false)
  return (
    <DropdownMenu>
      <Tooltip>
        <TooltipTrigger asChild>
          <DropdownMenuTrigger asChild>
            <Button variant="subtle" size="icon-sm" aria-label="Session actions">
              <Ellipsis />
            </Button>
          </DropdownMenuTrigger>
        </TooltipTrigger>
        <TooltipContent>Session actions</TooltipContent>
      </Tooltip>
      <DropdownMenuContent
        align="end"
        className="w-48"
        onCloseAutoFocus={(event) => {
          if (rename.current) {
            event.preventDefault()
            onRename()
          }
          rename.current = false
        }}
      >
        <DropdownMenuItem
          onSelect={() => {
            rename.current = true
          }}
        >
          <Pencil />
          Rename
        </DropdownMenuItem>
        <DropdownMenuItem>
          <Download />
          Export transcript
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem>
          <Archive />
          Archive
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
