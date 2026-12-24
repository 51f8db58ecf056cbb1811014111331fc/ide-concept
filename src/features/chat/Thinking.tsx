import { AgentRow } from '@/features/chat/AgentRow'
import { WorkingTime } from '@/features/chat/WorkingTime'

export function Thinking() {
  return (
    <AgentRow working>
      <WorkingTime />
    </AgentRow>
  )
}
