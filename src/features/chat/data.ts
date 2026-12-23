export type Message = ['you' | 'agent', string]

export interface SessionItem {
  id: string
  title: string
  branch: string
  age: string
  status: 'running' | 'done' | 'waiting' | 'idle'
  empty?: boolean
  log?: Message[]
  reply?: string
  thinkingTicks?: number
}

export const sampleSessions: SessionItem[] = [
  { id: 's1', title: 'Mark as done', branch: 'mark-done', age: '1m', status: 'waiting' },
  {
    id: 's2',
    title: 'Due dates',
    branch: 'mark-done',
    age: '3m',
    status: 'running',
    log: [
      ['you', "Plan due dates for todos. Don't change anything yet."],
      [
        'agent',
        "I'd add an optional `due` to `Todo` and sort by it in `list.ts`. I'm checking what else uses the list.",
      ],
    ],
    thinkingTicks: 130,
    reply: 'Nothing else uses it, so only the type and the sort need to change.',
  },
  {
    id: 's3',
    title: 'Storage',
    branch: 'mark-done',
    age: '1h',
    status: 'done',
    log: [
      ['you', 'Where are todos saved?'],
      [
        'agent',
        'In the browser, under the key `todos`. `load()` reads them when the app starts and `save()` writes them back after every change. Both are in `storage.ts`.',
      ],
    ],
  },
]
