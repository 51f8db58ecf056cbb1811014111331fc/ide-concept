export function animate(draw: (seconds: number) => void, forSeconds = Infinity) {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return
  let startedAt: number | undefined
  let request = requestAnimationFrame(function step(now) {
    startedAt ??= now
    const seconds = (now - startedAt) / 1000
    draw(Math.min(seconds, forSeconds))
    if (seconds < forSeconds) request = requestAnimationFrame(step)
  })
  return () => cancelAnimationFrame(request)
}
