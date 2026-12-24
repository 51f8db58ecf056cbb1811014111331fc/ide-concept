import { cn } from '@/shared/lib/cn'
import { circlingPath, joiningPath, RESTING_PATH, settlingPath } from '@/shared/ui/logoMotion'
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

function animate(path: SVGPathElement | null, pathAt: (seconds: number) => string) {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return
  let startedAt: number | undefined
  let request = requestAnimationFrame(function move(now) {
    startedAt ??= now
    path?.setAttribute('d', pathAt((now - startedAt) / 1000))
    request = requestAnimationFrame(move)
  })
  return () => cancelAnimationFrame(request)
}

export function JoiningLogo({ className, ...props }: LogoProps) {
  const pathRef = useRef<SVGPathElement>(null)
  useEffect(() => animate(pathRef.current, joiningPath), [])
  return <Logo {...props} pathRef={pathRef} className={cn('overflow-visible', className)} />
}

export function WorkingLogo({ working, className, ...props }: LogoProps & { working: boolean }) {
  const pathRef = useRef<SVGPathElement>(null)
  const circledSeconds = useRef(0)

  useEffect(() => {
    if (working)
      return animate(pathRef.current, (seconds) => {
        circledSeconds.current = seconds
        return circlingPath(seconds)
      })
    if (circledSeconds.current)
      return animate(pathRef.current, (seconds) => settlingPath(circledSeconds.current, seconds))
  }, [working])

  return <Logo {...props} pathRef={pathRef} className={cn('overflow-visible', className)} />
}
