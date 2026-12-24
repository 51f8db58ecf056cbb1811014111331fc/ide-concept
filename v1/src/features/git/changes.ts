import { agentActivity } from '@/features/activity/data'

export const CHANGED_FILES = Object.entries(agentActivity)
  .filter(([, activity]) => activity.kind === 'changed')
  .map(([path, { add = 0, del = 0, status = 'modified' }]) => ({ path, add, del, status }))

export type ChangedFile = (typeof CHANGED_FILES)[number]

export const CHANGE_KINDS: Record<ChangedFile['status'], { letter: string; text: string; bg: string }> = {
  added: { letter: 'A', text: 'text-added', bg: 'bg-added' },
  modified: { letter: 'M', text: 'text-modified', bg: 'bg-modified' },
  deleted: { letter: 'D', text: 'text-deleted', bg: 'bg-deleted' },
}
