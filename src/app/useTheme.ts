import { useAppSelector } from '@/app/hooks'
import { useEffect } from 'react'

const PREFERS_LIGHT = '(prefers-color-scheme: light)'

export function useTheme() {
  const theme = useAppSelector((state) => state.ui.theme)
  useEffect(() => {
    const light = theme === 'system' ? window.matchMedia(PREFERS_LIGHT).matches : theme === 'light'
    document.documentElement.classList.toggle('light', light)
  }, [theme])
}
