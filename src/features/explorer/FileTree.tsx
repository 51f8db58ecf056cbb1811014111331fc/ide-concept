import { useAppSelector } from '@/app/hooks'
import { sampleTree, type TreeNode } from '@/features/explorer/data'
import { TreeMenu, type TreeMenuTarget } from '@/features/explorer/TreeMenu'
import { TreeRow } from '@/features/explorer/TreeRow'
import { useState, type MouseEvent } from 'react'

const PLACEHOLDER_ROWS = [
  { width: '60%', indent: 0 },
  { width: '44%', indent: 0 },
  { width: '70%', indent: 14 },
  { width: '52%', indent: 14 },
  { width: '80%', indent: 28 },
  { width: '64%', indent: 28 },
  { width: '48%', indent: 14 },
  { width: '58%', indent: 0 },
  { width: '40%', indent: 0 },
]

export function FileTree() {
  const starting = useAppSelector((state) => state.ui.connection === 'starting')
  const [menu, setMenu] = useState<TreeMenuTarget | null>(null)

  if (starting) return <LoadingTree />

  const openMenu = (event: MouseEvent, node: TreeNode | null) => {
    event.preventDefault()
    event.stopPropagation()
    setMenu({ node, x: event.clientX, y: event.clientY })
  }

  return (
    <div className="flex min-h-full flex-col" onContextMenu={(event) => openMenu(event, null)}>
      <div role="tree" aria-label="Project files" className="py-1.5">
        {sampleTree.map((node) => (
          <TreeRow key={node.path} node={node} depth={0} onMenu={openMenu} />
        ))}
      </div>
      <TreeMenu target={menu} onClose={() => setMenu(null)} />
    </div>
  )
}

function LoadingTree() {
  return (
    <div aria-busy="true" aria-label="Loading project files" className="flex flex-col gap-3 px-3 py-3.5">
      {PLACEHOLDER_ROWS.map(({ width, indent }, index) => (
        <span
          key={index}
          className="h-[9px] rounded bg-muted-foreground/12"
          style={{ width, marginLeft: indent }}
        />
      ))}
    </div>
  )
}
