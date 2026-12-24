const RADIUS = 8
const CENTER = { x: 12, y: 8 }
const RESTING_OFFSET = 0.5
const EXTRA_OFFSET = 0.52
const SHRINK = 0.52
const MEET_AT = 1.7
const DAMPING = 3.1
const STIFFNESS = 9
const MOVE_SECONDS = 3
const REST_SECONDS = 4
const SETTLE_SECONDS = 1.5
const CIRCLING_SPEED = (2 * Math.PI) / 1.2
const SPEED_UP_SECONDS = 0.8

function ease(time: number, from: number, to: number) {
  const progress = Math.min(1, Math.max(0, (time - from) / (to - from)))
  return progress ** 3 * (10 + progress * (-15 + 6 * progress))
}

function spring(time: number, from: number) {
  const elapsed = Math.max(0, time - from)
  const swing = Math.cos(STIFFNESS * elapsed) + (DAMPING / STIFFNESS) * Math.sin(STIFFNESS * elapsed)
  return 1 - Math.exp(-DAMPING * elapsed) * swing
}

function circle(x: number, y: number, radius: number) {
  const [left, top, r, width] = [x - radius, y, radius, radius * 2].map((value) => value.toFixed(3))
  return `M${left} ${top}a${r} ${r} 0 1 0 ${width} 0a${r} ${r} 0 1 0 -${width} 0Z`
}

function bubbles(offset: number, radius: number, angle: number) {
  const x = offset * Math.cos(angle)
  const y = offset * Math.sin(angle)
  return circle(CENTER.x - x, CENTER.y - y, radius) + circle(CENTER.x + x, CENTER.y + y, radius)
}

function parted(seconds: number) {
  return ease(seconds, 0, 0.75)
}

function shrunk(seconds: number) {
  return ease(seconds, 0.2, 1)
}

export function joiningPath(seconds: number) {
  const time = seconds % (MOVE_SECONDS + REST_SECONDS)
  if (time > MOVE_SECONDS) return RESTING_PATH
  const offset = RESTING_OFFSET + EXTRA_OFFSET * (parted(time) - spring(time, MEET_AT))
  const size = 1 - SHRINK * (shrunk(time) - ease(time, 0.95, MEET_AT))
  return bubbles(RADIUS * offset, RADIUS * size, 2 * Math.PI * ease(time, 0.2, 1.75))
}

function circledAngle(seconds: number) {
  const speedUp = Math.min(seconds, SPEED_UP_SECONDS)
  return CIRCLING_SPEED * (speedUp ** 2 / (2 * SPEED_UP_SECONDS) + seconds - speedUp)
}

export function circlingPath(seconds: number) {
  const offset = RESTING_OFFSET + EXTRA_OFFSET * parted(seconds)
  const size = 1 - SHRINK * shrunk(seconds)
  return bubbles(RADIUS * offset, RADIUS * size, circledAngle(seconds))
}

export function settlingPath(circledSeconds: number, seconds: number) {
  const angle = circledAngle(circledSeconds)
  const restingAngle = (Math.floor(angle / Math.PI + 0.5) + 1) * Math.PI
  const slowDownSeconds = (2 * (restingAngle - angle)) / CIRCLING_SPEED
  if (seconds > slowDownSeconds + SETTLE_SECONDS) return RESTING_PATH
  const left = 1 - Math.min(1, seconds / slowDownSeconds)
  const apart = parted(circledSeconds) * (1 - spring(seconds, slowDownSeconds * 0.8))
  const small = shrunk(circledSeconds) * (1 - ease(seconds, 0, slowDownSeconds * 0.8))
  return bubbles(
    RADIUS * (RESTING_OFFSET + EXTRA_OFFSET * apart),
    RADIUS * (1 - SHRINK * small),
    restingAngle - (restingAngle - angle) * left ** 2,
  )
}

export const RESTING_PATH = bubbles(RADIUS * RESTING_OFFSET, RADIUS, 0)
