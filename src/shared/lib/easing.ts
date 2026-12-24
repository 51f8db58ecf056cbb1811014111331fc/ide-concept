export interface Spring {
  damping: number
  stiffness: number
}

export function ease(time: number, from: number, to: number) {
  const progress = Math.min(1, Math.max(0, (time - from) / (to - from)))
  return progress ** 3 * (10 + progress * (-15 + 6 * progress))
}

export function spring(time: number, from: number, { damping, stiffness }: Spring) {
  const elapsed = Math.max(0, time - from)
  const swing = Math.cos(stiffness * elapsed) + (damping / stiffness) * Math.sin(stiffness * elapsed)
  return 1 - Math.exp(-damping * elapsed) * swing
}

export function springSpeed(time: number, from: number, { damping, stiffness }: Spring) {
  const elapsed = Math.max(0, time - from)
  return Math.exp(-damping * elapsed) * (stiffness + damping ** 2 / stiffness) * Math.sin(stiffness * elapsed)
}
