import { animate } from '@/shared/lib/animate'
import { cn } from '@/shared/lib/cn'
import {
  introEyes,
  introSmile,
  restingEyes,
  SETTLE_SECONDS,
  smileAfterWork,
  smiles,
  workingEyes,
} from '@/shared/ui/logoMotion'
import { type Ref, useEffect, useId, useRef, useState } from 'react'

interface LogoProps {
  size?: number
  muted?: boolean
  happy?: boolean
  className?: string
}

const smileScale = (amount: number) => `scale(1 ${amount})`
const eyesVisibility = (smile: number) => (smile ? 'hidden' : 'visible')

export function Logo({ size = 26, muted, happy, className, ref }: LogoProps & { ref?: Ref<SVGSVGElement> }) {
  const gradientId = useId()
  const colour = muted ? 'currentColor' : `url(#${gradientId})`
  const smile = happy ? 1 : 0

  return (
    <svg
      ref={ref}
      width={size}
      height={(size * 2) / 3}
      viewBox="-0.9 -0.6 1.8 1.2"
      className={cn('overflow-visible', className)}
      aria-hidden="true"
    >
      <linearGradient id={gradientId} x1="0" y1="0" x2="0" y2="1">
        <stop stopColor="var(--eye-top)" />
        <stop offset="1" stopColor="var(--eye-bottom)" />
      </linearGradient>
      <g data-part="eyes" fill={colour} visibility={eyesVisibility(smile)}>
        {restingEyes.map((transform) => (
          <circle key={transform} r={1} transform={transform} />
        ))}
      </g>
      <g
        data-part="smile"
        fill="none"
        stroke={colour}
        strokeWidth={0.21}
        strokeLinecap="round"
        transform={smileScale(smile)}
      >
        {smiles.map((path) => (
          <path key={path} d={path} />
        ))}
      </g>
    </svg>
  )
}

function pose(logo: SVGSVGElement | null, transforms: string[], smile = 0) {
  const eyes = logo?.querySelector('[data-part=eyes]')
  eyes?.setAttribute('visibility', eyesVisibility(smile))
  transforms.forEach((transform, index) => eyes?.children[index].setAttribute('transform', transform))
  logo?.querySelector('[data-part=smile]')?.setAttribute('transform', smileScale(smile))
}

export function IntroLogo(props: LogoProps) {
  const logoRef = useRef<SVGSVGElement>(null)
  useEffect(() => animate((seconds) => pose(logoRef.current, introEyes(seconds), introSmile(seconds))), [])
  return <Logo {...props} ref={logoRef} />
}

interface WorkingLogoProps extends LogoProps {
  working: boolean
  staysHappy?: boolean
}

export function WorkingLogo({ working, staysHappy, ...props }: WorkingLogoProps) {
  const logoRef = useRef<SVGSVGElement>(null)
  const workedSeconds = useRef(0)
  const [startsHappy] = useState(staysHappy && !working)

  useEffect(() => {
    if (working)
      return animate((seconds) => {
        workedSeconds.current = seconds
        pose(logoRef.current, workingEyes(seconds))
      })
    const stoppedAt = workedSeconds.current
    if (stoppedAt)
      return animate(
        (seconds) =>
          pose(
            logoRef.current,
            workingEyes(stoppedAt + seconds, stoppedAt),
            smileAfterWork(seconds, staysHappy),
          ),
        SETTLE_SECONDS,
      )
  }, [working, staysHappy])

  return <Logo {...props} happy={startsHappy} ref={logoRef} />
}
