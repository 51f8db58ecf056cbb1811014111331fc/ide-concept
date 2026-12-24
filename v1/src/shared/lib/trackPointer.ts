export function trackPointer(onMove: (event: PointerEvent) => void, onEnd?: () => void) {
  const end = () => {
    document.removeEventListener('pointermove', onMove)
    document.removeEventListener('pointerup', end)
    onEnd?.()
  }
  document.addEventListener('pointermove', onMove)
  document.addEventListener('pointerup', end)
}
