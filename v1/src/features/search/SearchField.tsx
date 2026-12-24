import { SEARCH_SCOPES, type SearchScope } from '@/features/search/scopes'
import { Check, ChevronDown, Search } from 'lucide-react'
import { useRef } from 'react'

interface SearchFieldProps {
  query: string
  onQuery: (query: string) => void
  scope: SearchScope
  scopeOpen: boolean
  onToggleScopes: () => void
  onScope: (scope: SearchScope) => void
}

export function SearchField({ query, onQuery, scope, scopeOpen, onToggleScopes, onScope }: SearchFieldProps) {
  const inputRef = useRef<HTMLInputElement>(null)
  const scopeLabel = SEARCH_SCOPES.find(({ id }) => id === scope)!.label
  const pick = (next: SearchScope) => {
    onScope(next)
    inputRef.current?.focus()
  }
  return (
    <div className="flex h-14 shrink-0 items-center gap-3 border-b border-border px-4">
      <Search className="size-[18px] shrink-0 text-muted-foreground" />
      <input
        ref={inputRef}
        autoFocus
        value={query}
        onChange={(event) => onQuery(event.target.value)}
        aria-label="Search"
        placeholder={
          scope === 'all' ? 'Search files, code, sessions and commands' : `Search ${scopeLabel.toLowerCase()}`
        }
        className="min-w-0 flex-1 bg-transparent text-[16px] text-foreground outline-none placeholder:text-muted-foreground/70"
      />
      <div className="relative">
        <button
          onClick={onToggleScopes}
          aria-expanded={scopeOpen}
          className="flex h-7 cursor-pointer items-center gap-1.5 rounded-md border border-border-strong px-2.5 text-[12.5px] text-muted-foreground hover:text-foreground"
        >
          {scopeLabel}
          <ChevronDown className="size-3.5" />
        </button>
        {scopeOpen && (
          <div className="absolute right-0 top-9 z-10 w-40 rounded-lg border border-border-strong bg-titlebar p-1 shadow-xl">
            {SEARCH_SCOPES.map(({ id, label }) => (
              <button
                key={id}
                onClick={() => pick(id)}
                className="flex h-7 w-full cursor-pointer items-center gap-2 rounded-md px-2 text-left text-[13px] hover:bg-accent"
              >
                <span className="size-3.5">{scope === id && <Check className="size-3.5" />}</span>
                {label}
              </button>
            ))}
          </div>
        )}
      </div>
    </div>
  )
}
