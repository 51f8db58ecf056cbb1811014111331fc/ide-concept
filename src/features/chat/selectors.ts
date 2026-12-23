import type { RootState } from '@/app/store'

export const activeSession = ({ session }: RootState) =>
  session.list.find(({ id }) => id === session.activeId)

export const isRunning = (state: RootState) => {
  const session = activeSession(state)
  if (!session || session.empty) return false
  return session.log ? session.status === 'running' : state.session.running
}

export const whyBlocked = ({ ui }: RootState) => {
  if (ui.connection === 'starting') return 'The agent is starting'
  if (ui.connection === 'reconnecting') return 'You can send once it reconnects'
  if (ui.modelStatus === 'gone') return "The agent can't reply right now"
  return null
}
