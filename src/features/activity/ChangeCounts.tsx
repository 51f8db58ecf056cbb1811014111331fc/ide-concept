import { agentActivity } from '@/features/activity/data'

export function ChangeCounts({ path }: { path: string }) {
  const activity = agentActivity[path]
  if (activity?.kind !== 'changed') return null
  return (
    <span className="font-mono text-[11.5px]">
      <span className="text-success">+{activity.add}</span>{' '}
      <span className="text-danger">−{activity.del}</span>
    </span>
  )
}
