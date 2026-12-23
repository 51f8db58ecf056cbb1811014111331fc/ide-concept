type GitStatus = 'M' | 'A'

export interface TreeNode {
  path: string
  name: string
  dir?: boolean
  git?: GitStatus
  children?: TreeNode[]
}

export const sampleTree: TreeNode[] = [
  {
    path: 'src',
    name: 'src',
    dir: true,
    children: [
      {
        path: 'src/ui',
        name: 'ui',
        dir: true,
        children: [
          { path: 'src/ui/item.ts', name: 'item.ts', git: 'M' },
          { path: 'src/ui/list.ts', name: 'list.ts' },
        ],
      },
      { path: 'src/main.ts', name: 'main.ts' },
      { path: 'src/storage.ts', name: 'storage.ts' },
      { path: 'src/todos.ts', name: 'todos.ts', git: 'M' },
    ],
  },
  {
    path: 'test',
    name: 'test',
    dir: true,
    children: [{ path: 'test/todos.test.ts', name: 'todos.test.ts', git: 'A' }],
  },
  { path: 'package.json', name: 'package.json' },
  { path: 'README.md', name: 'README.md' },
]

export const relatedFiles: Record<string, { imports: string[]; usedBy: string[]; tests: string[] }> = {
  'src/todos.ts': {
    imports: ['src/storage.ts'],
    usedBy: ['src/ui/item.ts', 'src/ui/list.ts'],
    tests: ['test/todos.test.ts'],
  },
  'src/storage.ts': { imports: ['src/todos.ts'], usedBy: ['src/todos.ts'], tests: [] },
  'src/main.ts': { imports: ['src/ui/list.ts'], usedBy: [], tests: [] },
  'src/ui/item.ts': { imports: ['src/todos.ts'], usedBy: ['src/ui/list.ts'], tests: [] },
  'src/ui/list.ts': { imports: ['src/todos.ts', 'src/ui/item.ts'], usedBy: ['src/main.ts'], tests: [] },
  'test/todos.test.ts': { imports: ['src/todos.ts'], usedBy: [], tests: [] },
}
