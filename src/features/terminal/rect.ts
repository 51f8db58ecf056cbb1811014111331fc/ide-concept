export const DEFAULT_SIZE = { width: 640, height: 400 }

const MIN_SIZE = { width: 480, height: 260 }

export const EDGE = 12

const RECT_KEY = 'terminal.rect.v3'

export interface Rect {
  left: number
  top: number
  width: number
  height: number
}

export function loadRect(): Rect | null {
  try {
    const raw = localStorage.getItem(RECT_KEY)
    return raw ? (JSON.parse(raw) as Rect) : null
  } catch {
    return null
  }
}

export function saveRect(rect: Rect) {
  try {
    localStorage.setItem(RECT_KEY, JSON.stringify(rect))
  } catch {}
}

export interface Bounds {
  left: number
  top: number
  right: number
  bottom: number
}

export function clampRect(r: Rect, b: Bounds): Rect {
  const width = Math.min(Math.max(r.width, MIN_SIZE.width), b.right - b.left)
  const height = Math.min(Math.max(r.height, MIN_SIZE.height), b.bottom - b.top)
  return {
    width,
    height,
    left: Math.min(Math.max(r.left, b.left), b.right - width),
    top: Math.min(Math.max(r.top, b.top), b.bottom - height),
  }
}
