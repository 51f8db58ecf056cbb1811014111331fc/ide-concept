import { useAppDispatch } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { ItemForm } from '@/features/agents/ItemForm'
import { ItemHeader } from '@/features/agents/ItemHeader'
import { ItemList } from '@/features/agents/ItemList'
import { useAgentsDialog } from '@/features/agents/useAgentsDialog'
import { IconButton } from '@/shared/ui/IconButton'
import { X } from 'lucide-react'
import { useEffect, useState } from 'react'

export function AgentsDialog() {
  const dispatch = useAppDispatch()
  const dialog = useAgentsDialog()
  const [query, setQuery] = useState<string | null>(null)
  const { selection, item, isDraft, nameTaken, update } = dialog
  const close = () => dispatch(uiActions.setAgentsOpen(false))

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || document.querySelector('[role="menu"]')) return
      if (query === null) close()
      else setQuery(null)
    }
    document.addEventListener('keydown', onKeyDown)
    return () => document.removeEventListener('keydown', onKeyDown)
  })

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/40"
      onMouseDown={(event) => event.target === event.currentTarget && close()}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label="Agents and skills"
        className="flex h-[min(720px,calc(100vh-48px))] w-[min(1040px,calc(100vw-48px))] overflow-hidden rounded-[12px] border border-border-strong bg-background text-foreground shadow-[0_24px_70px_-12px_rgba(0,0,0,.55),0_2px_8px_rgba(0,0,0,.2)]"
      >
        <ItemList dialog={dialog} query={query} onQuery={setQuery} />
        <main className="flex min-w-0 flex-1 flex-col">
          {item ? (
            <>
              <ItemHeader dialog={dialog} item={item} onClose={close} />
              <ItemForm
                key={`${selection.kind}:${item.id}`}
                kind={selection.kind}
                item={item}
                update={update}
                taken={nameTaken}
                isDraft={isDraft}
              />
            </>
          ) : (
            <>
              <div className="flex h-14 shrink-0 items-center justify-end border-b border-border px-3">
                <IconButton label="Close" onClick={close}>
                  <X />
                </IconButton>
              </div>
              <p className="m-0 p-6 text-[13px] text-muted-foreground">
                Pick an agent or skill, or make a new one.
              </p>
            </>
          )}
        </main>
      </div>
    </div>
  )
}
