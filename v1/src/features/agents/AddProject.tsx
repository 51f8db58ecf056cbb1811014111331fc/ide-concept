import { useAppDispatch } from '@/app/hooks'
import { agentActions } from '@/features/agents/agentsSlice'
import { FIELD_CLASS } from '@/features/agents/fields'
import { cn } from '@/shared/lib/cn'
import { useState } from 'react'

export function AddProject({ onDone }: { onDone: (name: string | null) => void }) {
  const dispatch = useAppDispatch()
  const [path, setPath] = useState('')
  const commit = () => {
    const folder = path.trim().replace(/\/+$/, '')
    if (!folder) return onDone(null)
    dispatch(agentActions.addProject(folder))
    onDone(folder.split('/').pop()!)
  }
  return (
    <input
      autoFocus
      value={path}
      onChange={(event) => setPath(event.target.value)}
      onKeyDown={(event) => {
        if (event.key === 'Enter') commit()
        if (event.key === 'Escape') {
          event.stopPropagation()
          onDone(null)
        }
      }}
      onBlur={commit}
      placeholder="Folder path, like ~/code/my-app"
      aria-label="Project folder"
      className={cn(FIELD_CLASS, 'h-[30px] font-mono text-[12px]')}
    />
  )
}
