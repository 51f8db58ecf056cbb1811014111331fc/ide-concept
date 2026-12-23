import type { Access, Agent, Skill, Thinking } from '@/features/agents/types'

interface Project {
  name: string
  path: string
}

export const sampleProjects: Project[] = [
  { name: 'todo-app', path: '~/code/todo-app' },
  { name: 'weather-app', path: '~/code/weather-app' },
  { name: 'portfolio', path: '~/code/portfolio' },
]

export const sampleSkills: Skill[] = [
  {
    id: 'release-notes',
    name: 'release-notes',
    when: 'Use when writing release notes from merged changes',
    personal: false,
    projects: ['todo-app'],
    on: true,
    instructions:
      '## Steps\n1. Read merged PRs since the last tag\n2. Group them as Added, Changed, Fixed\n3. One line per change, user-facing words\n4. Link each line to its PR\n\n## Avoid\n- Internal refactors and test-only changes',
  },
  {
    id: 'review-pr',
    name: 'review-pr',
    when: 'Use when reviewing a pull request for bugs and style',
    personal: false,
    projects: ['todo-app'],
    on: true,
    instructions:
      '## Steps\n1. Read the diff against the base branch\n2. Flag bugs first, then style\n3. Quote the line for each comment\n\n## Avoid\n- Nits on generated files',
  },
  {
    id: 'write-tests',
    name: 'write-tests',
    when: 'Use when adding or changing tests',
    personal: false,
    projects: ['todo-app'],
    on: false,
    instructions: '- One behavior per test\n- Name the test after what the user sees',
  },
  {
    id: 'commit-style',
    name: 'commit-style',
    when: 'Use when writing commit messages',
    personal: true,
    projects: [],
    on: true,
    instructions: '- Imperative subject under 60 characters\n- Body says why, not what',
  },
  {
    id: 'explain-code',
    name: 'explain-code',
    when: 'Use when asked how a piece of code works',
    personal: true,
    projects: [],
    on: true,
    instructions: '- Start from the entry point\n- Name the files you read',
  },
]

const agentDefaults = {
  skills: [],
  model: 'Claude Opus 5.5',
  thinking: 'medium' as Thinking,
  canEdit: 'Ask first' as Access,
  canRun: 'Ask first' as Access,
}

export const sampleAgents: Agent[] = [
  {
    ...agentDefaults,
    id: 'reviewer',
    name: 'reviewer',
    when: 'Reviews diffs the way the team does',
    personal: false,
    projects: ['todo-app', 'weather-app'],
    on: true,
    instructions:
      'Review like the team does: bugs first, then naming.\nQuote the line for every comment.\nNever block on style alone.',
    skills: ['review-pr', 'commit-style'],
  },
  {
    ...agentDefaults,
    id: 'release-bot',
    name: 'release-bot',
    when: 'Cuts a release and writes the notes',
    personal: false,
    projects: ['todo-app'],
    on: true,
    instructions: 'Tag the release, then write notes from merged PRs.',
    skills: ['release-notes'],
    canRun: 'Allow',
  },
  {
    ...agentDefaults,
    id: 'tester',
    name: 'tester',
    when: 'Writes the tests and runs them',
    personal: true,
    projects: [],
    on: false,
    instructions: 'Every change ships with a test.',
    skills: ['write-tests'],
  },
]
