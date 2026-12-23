export const agentActivity: Record<
  string,
  { kind: 'changed' | 'read'; add?: number; del?: number; live?: boolean; status?: 'added' | 'deleted' }
> = {
  'src/todos.ts': { kind: 'changed', add: 8, del: 3, live: true },
  'src/ui/item.ts': { kind: 'changed', add: 3, del: 1 },
  'test/todos.test.ts': { kind: 'changed', add: 8, del: 0, status: 'added' },
  'src/storage.ts': { kind: 'read' },
  'src/ui/list.ts': { kind: 'read' },
}
