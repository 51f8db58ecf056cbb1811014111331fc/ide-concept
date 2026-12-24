import { animate } from '@/shared/lib/animate'
import { cn } from '@/shared/lib/cn'
import { introEyes, restingEyes, SETTLE_SECONDS, workingEyes } from '@/shared/ui/logoMotion'
import { type Ref, useEffect, useRef } from 'react'

interface LogoProps {
  size?: number
  className?: string
}

export function Logo({ size = 26, className, eyesRef }: LogoProps & { eyesRef?: Ref<SVGGElement> }) {
  return (
    <svg
      width={size}
      height={(size * 2) / 3}
      viewBox="-0.9 -0.6 1.8 1.2"
      fill="currentColor"
      className={cn('overflow-visible', className)}
      aria-hidden="true"
    >
      <g ref={eyesRef}>
        {restingEyes.map((transform) => (
          <circle key={transform} r={1} transform={transform} />
        ))}
      </g>
    </svg>
  )
}

function moveEyes(eyes: SVGGElement | null, transforms: string[]) {
  transforms.forEach((transform, index) => eyes?.children[index].setAttribute('transform', transform))
}

export function IntroLogo(props: LogoProps) {
  const eyesRef = useRef<SVGGElement>(null)
  useEffect(() => animate((seconds) => moveEyes(eyesRef.current, introEyes(seconds))), [])
  return <Logo {...props} eyesRef={eyesRef} />
}

export function WorkingLogo({ working, ...props }: LogoProps & { working: boolean }) {
  const eyesRef = useRef<SVGGElement>(null)
  const workedSeconds = useRef(0)

  useEffect(() => {
    if (working)
      return animate((seconds) => {
        workedSeconds.current = seconds
        moveEyes(eyesRef.current, workingEyes(seconds))
      })
    const stoppedAt = workedSeconds.current
    if (stoppedAt)
      return animate(
        (seconds) => moveEyes(eyesRef.current, workingEyes(stoppedAt + seconds, stoppedAt)),
        SETTLE_SECONDS,
      )
  }, [working])

  return <Logo {...props} eyesRef={eyesRef} />
}
