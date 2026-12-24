import { agentActivity } from '@/features/activity/data'
import { LineCounts } from '@/features/activity/LineCounts'
import { LiveDot } from '@/features/activity/LiveDot'
import { Eye } from 'lucide-react'

export function ActivityBadge({ path }: { path: string }) {
  const activity = agentActivity[path]
  if (!activity) return null
  if (activity.kind === 'read')
    return <Eye aria-label="Read by the agent" className="size-3.5 shrink-0 text-muted-foreground" />
  return (
    <span className="flex items-center gap-1 text-[11px] leading-4">
      {activity.live && <LiveDot />}
      <LineCounts add={activity.add} del={activity.del} />
    </span>
  )
}
