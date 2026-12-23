import type { TreeNode } from '@/features/explorer/data'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/shared/ui/DropdownMenu'
import { FilePlus, FolderPlus, Pencil, Trash2 } from 'lucide-react'

export interface TreeMenuTarget {
  node: TreeNode | null
  x: number
  y: number
}

export function TreeMenu({ target, onClose }: { target: TreeMenuTarget | null; onClose: () => void }) {
  const node = target?.node
  const inFolder = !node || node.dir
  return (
    <DropdownMenu modal={false} open={!!target} onOpenChange={(open) => !open && onClose()}>
      <DropdownMenuTrigger asChild>
        <span
          aria-hidden="true"
          className="pointer-events-none fixed size-0"
          style={{ left: target?.x, top: target?.y }}
        />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" sideOffset={2} className="w-44">
        {inFolder && (
          <>
            <DropdownMenuItem>
              <FilePlus />
              New file
            </DropdownMenuItem>
            <DropdownMenuItem>
              <FolderPlus />
              New folder
            </DropdownMenuItem>
          </>
        )}
        {node && inFolder && <DropdownMenuSeparator />}
        {node && (
          <>
            <DropdownMenuItem>
              <Pencil />
              Rename
            </DropdownMenuItem>
            <DropdownMenuItem className="text-deleted [&_svg]:text-deleted">
              <Trash2 />
              Delete
            </DropdownMenuItem>
          </>
        )}
      </DropdownMenuContent>
    </DropdownMenu>
  )
}
