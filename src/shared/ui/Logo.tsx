import { cn } from '@/shared/lib/cn'
import { circlingPath, joiningPath, RESTING_PATH } from '@/shared/ui/logoMotion'
import { type Ref, useEffect, useRef } from 'react'

interface LogoProps {
  size?: number
  className?: string
}

export function Logo({ size = 26, className, pathRef }: LogoProps & { pathRef?: Ref<SVGPathElement> }) {
  return (
    <svg
      width={size}
      height={(size * 2) / 3}
      viewBox="0 0 24 16"
      fill="currentColor"
      fillRule="evenodd"
      className={className}
      aria-hidden="true"
    >
      <path ref={pathRef} d={RESTING_PATH} />
    </svg>
  )
}

function MovingLogo({ pathAt, className, ...props }: LogoProps & { pathAt: (seconds: number) => string }) {
  const pathRef = useRef<SVGPathElement>(null)

  useEffect(() => {
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return
    let startedAt: number | undefined
    let request = requestAnimationFrame(function move(now) {
      startedAt ??= now
      pathRef.current?.setAttribute('d', pathAt((now - startedAt) / 1000))
      request = requestAnimationFrame(move)
    })
    return () => cancelAnimationFrame(request)
  }, [pathAt])

  return <Logo {...props} pathRef={pathRef} className={cn('overflow-visible', className)} />
}

export function JoiningLogo(props: LogoProps) {
  return <MovingLogo {...props} pathAt={joiningPath} />
}

export function CirclingLogo(props: LogoProps) {
  return <MovingLogo {...props} pathAt={circlingPath} />
}
