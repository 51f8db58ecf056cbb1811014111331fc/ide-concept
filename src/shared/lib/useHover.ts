import { useRef, useState } from 'react'

export function useHover(openDelay: number, closeDelay: number) {
  const [open, setOpen] = useState(false)
  const timer = useRef<number>(undefined)

  const setLater = (next: boolean, delay: number) => {
    window.clearTimeout(timer.current)
    timer.current = window.setTimeout(() => setOpen(next), delay)
  }
  const toggle = () => {
    window.clearTimeout(timer.current)
    setOpen((on) => !on)
  }

  return {
    open,
    enter: () => setLater(true, openDelay),
    leave: () => setLater(false, closeDelay),
    toggle,
  }
}
