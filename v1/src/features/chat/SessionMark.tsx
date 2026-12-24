import type { SessionItem } from '@/features/chat/data'
import { statusDot } from '@/features/chat/statusDot'
import { cn } from '@/shared/lib/cn'
import { IntroLogo, WorkingLogo } from '@/shared/ui/Logo'

interface SessionMarkProps {
  session: SessionItem
  size: number
}

export function SessionMark({ session: { status, empty }, size }: SessionMarkProps) {
  if (empty) return <IntroLogo size={size} className="shrink-0" />
  if (status === 'running' || status === 'done')
    return <WorkingLogo working={status === 'running'} staysHappy size={size} className="shrink-0" />
  return <span className={cn('mx-1 size-2 shrink-0 rounded-full', statusDot[status])} />
}
