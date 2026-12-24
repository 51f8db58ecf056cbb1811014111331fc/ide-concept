import { ease, type Spring, spring, springSpeed } from '@/shared/lib/easing'

const FIRST_MOVE = 0.15
const FLIP_EVERY = 1.5
const FLIP = { damping: 1.8, stiffness: 4.1 }
const SPIN = { damping: 2.7, stiffness: 3.6 }
const BOUNCE = { damping: 7, stiffness: 14 }
const SPINNING_STRETCH = 0.4
const OPEN = { damping: 7, stiffness: 14 }
const OPEN_DELAY = 0.34
const CLOSE_SECONDS = 0.4

const GAP = 0.52
const SPINNING_GAP = 0.2
const BUBBLE_RADIUS = 0.36
const EYE_WIDTH = 0.34
const EYE_HEIGHT = 0.56

const SMILE_FROM = 0.95
const SMILE_TO = 2.4
const SMILE = { damping: 14, stiffness: 18 }
const BLINKS_AFTER_WORK = [SMILE_FROM, SMILE_TO]
const INTRO_SMILE_FROM = 3.3
const INTRO_SMILE_TO = 4.8
const INTRO_BLINKS = [1.6, 1.9, INTRO_SMILE_FROM, INTRO_SMILE_TO]
const BLINK_SECONDS = 0.09
const SHUT = 0.88

export const SETTLE_SECONDS = 3

const INTRO_OPENS_AT = 0.6
const INTRO_SECONDS = 5.8

const mix = (from: number, to: number, share: number) => from + (to - from) * share

function flipsBefore(time: number) {
  const count = Math.max(0, Math.ceil((time - FIRST_MOVE) / FLIP_EVERY))
  return Array.from({ length: count }, (_, index) => FIRST_MOVE + index * FLIP_EVERY)
}

const total = (values: number[]) => values.reduce((sum, value) => sum + value, 0)

const shutness = (seconds: number, blinks: number[]) =>
  total(blinks.map((at) => Math.max(0, 1 - Math.abs(seconds - at) / BLINK_SECONDS)))

interface Pose {
  angle: number
  speed: number
  open: number
  shut: number
}

function eyesIn({ angle, speed, open, shut }: Pose) {
  const distance = GAP + SPINNING_GAP * speed
  const width = mix(BUBBLE_RADIUS, EYE_WIDTH, open)
  const height = mix(BUBBLE_RADIUS, EYE_HEIGHT, open) * (1 - SHUT * shut)
  const stretch = 1 + SPINNING_STRETCH * speed
  const direction = (angle * 180) / Math.PI + 90
  const shape = `rotate(${direction}) scale(${stretch} ${stretch ** -0.8}) rotate(${-direction}) scale(${width} ${height})`

  return [-1, 1].map((side) => {
    const x = side * distance * Math.cos(angle)
    const y = side * distance * Math.sin(angle)
    return `translate(${x} ${y}) ${shape}`
  })
}

function turn(time: number, from: number, pace: Spring) {
  const arrival = from + (Math.PI - Math.atan2(pace.stiffness, pace.damping)) / pace.stiffness
  if (time < arrival) return { share: spring(time, from, pace), speed: springSpeed(time, from, pace) }
  const elapsed = time - arrival
  const speed = springSpeed(arrival, from, pace) * Math.exp(-BOUNCE.damping * elapsed)
  return { share: 1 + (speed / BOUNCE.stiffness) * Math.sin(BOUNCE.stiffness * elapsed), speed }
}

const speedShare = (speed: number, { stiffness }: Spring) => Math.min(1, Math.abs(speed) / (stiffness * 0.62))

const closing = (seconds: number) => 1 - ease(seconds, FIRST_MOVE, FIRST_MOVE + CLOSE_SECONDS)

export const smiles = [-GAP, GAP].map((x) => `M${x - 0.333} 0a0.34 0.357 0 0 1 0.666 0`)

function smileBetween(seconds: number, from: number, to: number) {
  if (seconds < from || seconds >= to) return 0
  return spring(seconds, from, SMILE) * (1 - ease(seconds, to - BLINK_SECONDS, to))
}

export const smileAfterWork = (seconds: number, staysHappy = false) =>
  smileBetween(seconds, SMILE_FROM, staysHappy ? SETTLE_SECONDS + BLINK_SECONDS : SMILE_TO)

export const introSmile = (seconds: number) =>
  smileBetween(seconds % INTRO_SECONDS, INTRO_SMILE_FROM, INTRO_SMILE_TO)

export const restingEyes = eyesIn({ angle: 0, speed: 0, open: 1, shut: 0 })

export function workingEyes(seconds: number, stoppedAt = Infinity) {
  const flips = flipsBefore(Math.min(seconds, stoppedAt))
  const opensAt = Math.max(stoppedAt, (flips.at(-1) ?? 0) + OPEN_DELAY)
  const turns = flips.map((at) => turn(seconds, at, FLIP))
  return eyesIn({
    angle: Math.PI * total(turns.map(({ share }) => share)),
    speed: speedShare(total(turns.map(({ speed }) => speed)), FLIP),
    open: closing(seconds) + spring(seconds, opensAt, OPEN),
    shut: shutness(
      seconds,
      BLINKS_AFTER_WORK.map((delay) => stoppedAt + delay),
    ),
  })
}

export function introEyes(seconds: number) {
  const time = seconds % INTRO_SECONDS
  const { share, speed } = turn(time, FIRST_MOVE, SPIN)
  return eyesIn({
    angle: 2 * Math.PI * share,
    speed: speedShare(speed, SPIN),
    open: closing(time) + spring(time, INTRO_OPENS_AT, OPEN),
    shut: shutness(time, INTRO_BLINKS),
  })
}
