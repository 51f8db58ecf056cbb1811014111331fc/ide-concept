type Screen = 'start' | 'workspace'
export type Connection = 'ready' | 'starting' | 'reconnecting'
export type ModelStatus = 'ok' | 'limited' | 'gone'
export type Theme = 'light' | 'dark' | 'system'

interface DemoState {
  screen: Screen
  onboarding: number | null
  connection: Connection
  modelStatus: ModelStatus
  gitRepo: boolean
  theme: Theme
}

const DEMOS: Record<string, Partial<DemoState>> = {
  start: { screen: 'start' },
  onboarding: { screen: 'start', onboarding: 0 },
  starting: { connection: 'starting' },
  reconnecting: { connection: 'reconnecting' },
  limited: { modelStatus: 'limited' },
  'model-gone': { modelStatus: 'gone' },
  'no-git': { gitRepo: false },
}

const params = new URLSearchParams(location.search)

export const demoState: DemoState = {
  screen: 'workspace',
  onboarding: null,
  connection: 'ready',
  modelStatus: 'ok',
  gitRepo: true,
  theme: params.get('theme') === 'light' ? 'light' : 'dark',
  ...DEMOS[params.get('state') ?? ''],
}
