import { useEffect, type RefObject } from 'react'

const OPEN_MENU = '[role=menu][data-state=open]'
const MENU_PORTAL = '[data-radix-popper-content-wrapper]'

export function useDismiss(open: boolean, inside: RefObject<HTMLElement | null>[], onDismiss: () => void) {
  useEffect(() => {
    if (!open) return
    const onMouseDown = (event: MouseEvent) => {
      const target = event.target as HTMLElement
      if (inside.some((ref) => ref.current?.contains(target)) || target.closest(MENU_PORTAL)) return
      onDismiss()
    }
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && !document.querySelector(OPEN_MENU)) onDismiss()
    }
    document.addEventListener('mousedown', onMouseDown)
    document.addEventListener('keydown', onKeyDown)
    return () => {
      document.removeEventListener('mousedown', onMouseDown)
      document.removeEventListener('keydown', onKeyDown)
    }
  })
}
