export type SearchScope = 'all' | 'files' | 'code' | 'sessions' | 'commands'

export const SEARCH_SCOPES: { id: SearchScope; label: string }[] = [
  { id: 'all', label: 'Everything' },
  { id: 'files', label: 'Files' },
  { id: 'code', label: 'Code' },
  { id: 'sessions', label: 'Sessions' },
  { id: 'commands', label: 'Commands' },
]
