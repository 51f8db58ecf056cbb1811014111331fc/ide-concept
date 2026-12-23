import type { SessionItem } from '@/features/chat/data'

export const statusDot: Record<SessionItem['status'], string> = {
  running: 'bg-primary',
  waiting: 'bg-warning',
  done: 'bg-success',
  idle: 'bg-muted-foreground/50',
}
