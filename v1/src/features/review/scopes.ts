export const DIFF_SCOPES = {
  session: 'This session',
  turn: 'Last turn only',
  branch: 'Branch vs main',
  unstaged: 'Unstaged',
}

export type DiffScope = keyof typeof DIFF_SCOPES

export const SCOPE_NOTES: Partial<Record<DiffScope, string>> = {
  turn: 'The last turn only touched this file.',
  branch: 'Nothing else differs from main yet.',
  unstaged: 'All of these changes are unstaged.',
}
