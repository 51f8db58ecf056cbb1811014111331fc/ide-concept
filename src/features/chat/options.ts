export const MODELS = [
  'DeepSeek V4.1 Flash Free',
  'Claude Opus 5.5',
  'Claude Sonnet 5.5',
  'Claude Haiku 5.5',
  'GPT-5',
  'Local · qwen3-coder',
]

export const REASONING = ['low', 'medium', 'high', 'max']

export const AGENTS = [
  { name: 'Build', hint: 'Writes code and runs commands' },
  { name: 'Plan', hint: 'Reads and plans, never edits' },
  { name: 'Review', hint: 'Reviews the diff and comments' },
]

export const PERMISSIONS = [
  { name: 'Ask first', hint: 'Asks before every edit or command' },
  { name: 'Auto-edit', hint: 'Edits files, asks before commands' },
  { name: 'Full access', hint: 'Never asks' },
]
