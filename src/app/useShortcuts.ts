import { useAppDispatch } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { useEffect } from 'react'

const SHORTCUTS = {
  s: () => uiActions.setSearchOpen(true),
  f: () => uiActions.toggleTree(),
  1: () => uiActions.setLayout('code'),
  2: () => uiActions.setLayout('split'),
  3: () => uiActions.setLayout('chat'),
}

export function useShortcuts() {
  const dispatch = useAppDispatch()
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!(event.metaKey || event.ctrlKey) || event.altKey || event.shiftKey) return
      const action = SHORTCUTS[event.key.toLowerCase() as keyof typeof SHORTCUTS]
      if (!action) return
      event.preventDefault()
      dispatch(action())
    }
    document.addEventListener('keydown', onKeyDown)
    return () => document.removeEventListener('keydown', onKeyDown)
  }, [dispatch])
}
