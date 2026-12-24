import { useAppDispatch } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { ResultList } from '@/features/search/ResultList'
import { ResultPreview } from '@/features/search/ResultPreview'
import type { SearchScope } from '@/features/search/scopes'
import { SearchField } from '@/features/search/SearchField'
import { SearchFooter } from '@/features/search/SearchFooter'
import { useSearchItems, type SearchItem } from '@/features/search/useSearchItems'
import { useEffect, useState, type KeyboardEvent } from 'react'

export function SearchPalette() {
  const dispatch = useAppDispatch()
  const [query, setQuery] = useState('')
  const [scope, setScope] = useState<SearchScope>('all')
  const [openMenu, setOpenMenu] = useState<'scope' | 'actions' | null>(null)
  const [selected, setSelected] = useState(0)
  const items = useSearchItems(query, scope)
  const current: SearchItem | undefined = items[selected]

  useEffect(() => setSelected(0), [query, scope])

  const close = () => dispatch(uiActions.setSearchOpen(false))
  const toggleMenu = (menu: 'scope' | 'actions') => setOpenMenu(openMenu === menu ? null : menu)
  const run = (item?: SearchItem) => {
    if (!item) return
    item.run()
    close()
  }

  const keys: Record<string, () => void> = {
    Escape: () => (openMenu ? setOpenMenu(null) : close()),
    ArrowDown: () => setSelected(Math.min(items.length - 1, selected + 1)),
    ArrowUp: () => setSelected(Math.max(0, selected - 1)),
    Enter: () => run(current),
  }
  const onKeyDown = (event: KeyboardEvent) => {
    if (!keys[event.key]) return
    event.preventDefault()
    keys[event.key]()
  }

  return (
    <div
      className="fixed inset-0 z-50 flex justify-center bg-black/45 pt-[12vh] backdrop-blur-[2px]"
      onMouseDown={close}
    >
      <div
        role="dialog"
        aria-label="Search"
        onMouseDown={(event) => event.stopPropagation()}
        onKeyDown={onKeyDown}
        className="search-palette relative flex h-[min(480px,76vh)] w-[min(880px,calc(100vw-32px))] flex-col overflow-hidden rounded-xl border border-border-strong bg-panel shadow-[0_24px_80px_-12px_rgba(0,0,0,.6)]"
      >
        <SearchField
          query={query}
          onQuery={setQuery}
          scope={scope}
          scopeOpen={openMenu === 'scope'}
          onToggleScopes={() => toggleMenu('scope')}
          onScope={(next) => {
            setScope(next)
            setOpenMenu(null)
          }}
        />
        <div className="flex min-h-0 flex-1">
          <ResultList items={items} selected={selected} query={query} onSelect={setSelected} onRun={run} />
          {current && <ResultPreview item={current} />}
        </div>
        <SearchFooter
          count={items.length}
          item={current}
          actionsOpen={openMenu === 'actions'}
          onToggleActions={() => toggleMenu('actions')}
          onRun={() => run(current)}
          onClose={close}
        />
      </div>
    </div>
  )
}
