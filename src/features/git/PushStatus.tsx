import { useAppSelector } from '@/app/hooks'
import { PUSH_MS, useCommit } from '@/features/git/useCommit'
import { copyText } from '@/shared/lib/copyText'
import { Button } from '@/shared/ui/Button'
import { ArrowUp, Check } from 'lucide-react'
import { useEffect, useState } from 'react'

function PushProgress() {
  const [full, setFull] = useState(false)
  useEffect(() => {
    const id = requestAnimationFrame(() => setFull(true))
    return () => cancelAnimationFrame(id)
  }, [])
  return (
    <span
      role="status"
      className="relative mx-1 flex h-5 min-w-[150px] shrink-0 items-center gap-1.5 overflow-hidden rounded-[5px] bg-info/10 px-2 text-[12px] text-info"
    >
      <span
        aria-hidden="true"
        className="absolute inset-y-0 left-0 bg-info/15 transition-[width] ease-linear"
        style={{ width: full ? '100%' : '0%', transitionDuration: `${PUSH_MS}ms` }}
      />
      <ArrowUp className="relative size-3" />
      <span className="relative">Pushing 1 commit</span>
    </span>
  )
}

export function PushStatus() {
  const { phase, sha } = useAppSelector((state) => state.git)
  const { push } = useCommit()
  if (phase === 'committed')
    return (
      <span className="flex h-full shrink-0 items-center gap-1.5 pl-2">
        <span className="flex items-center gap-1 text-[12px] text-muted-foreground">
          <ArrowUp className="size-3" />1 to push
        </span>
        <Button size="xs" onClick={push}>
          Push
        </Button>
      </span>
    )
  if (phase === 'pushing') return <PushProgress />
  if (phase === 'pushed')
    return (
      <button
        onClick={() => copyText(sha ?? '')}
        aria-label={`Pushed ${sha}. Copy commit id`}
        className="mx-1 flex h-5 shrink-0 cursor-pointer items-center gap-1.5 rounded-[5px] bg-added/10 px-2 text-[12px] text-added"
      >
        <Check className="size-3" strokeWidth={2.5} />
        Pushed <span className="font-mono text-foreground">{sha}</span>
      </button>
    )
  return (
    <span className="flex h-6 shrink-0 items-center gap-1 px-2 text-[12px] text-muted-foreground">
      <Check className="size-3" />
      Clean
    </span>
  )
}
