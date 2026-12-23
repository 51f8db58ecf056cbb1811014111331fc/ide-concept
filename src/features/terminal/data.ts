export const project = { name: 'todo-app', path: '~/code/todo-app' }

export const terminalOutput: Record<string, string[]> = {
  'npm test': [
    '',
    ' ✓ test/todos.test.ts (1 test)',
    '',
    ' Test Files  1 passed (1)',
    '      Tests  1 passed (1)',
    '   Duration  212ms',
    '',
  ],
  'npm run dev': ['', '  VITE ready in 184 ms', '', '  ➜  Local:   http://localhost:5173/', ''],
  'git status -s': [' M src/todos.ts', ' M src/ui/item.ts', '?? test/todos.test.ts'],
}
