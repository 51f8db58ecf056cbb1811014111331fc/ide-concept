import { observeSize } from '@/shared/lib/observeSize'
import { useEffect, useState, type CSSProperties, type RefObject } from 'react'

const FADE = '24px'

export function useEdgeFade(
  ref: RefObject<HTMLElement | null>,
  axis: 'x' | 'y' = 'x',
  contentKey?: string,
): CSSProperties {
  const [hidden, setHidden] = useState({ before: false, after: false })

  useEffect(() => {
    const element = ref.current
    if (!element) return
    const update = () => {
      const { scrollLeft, clientWidth, scrollWidth, scrollTop, clientHeight, scrollHeight } = element
      setHidden(
        axis === 'x'
          ? { before: scrollLeft > 0, after: scrollLeft + clientWidth < scrollWidth - 1 }
          : { before: scrollTop > 0, after: scrollTop + clientHeight < scrollHeight - 1 },
      )
    }
    update()
    element.addEventListener('scroll', update, { passive: true })
    const stopObserving = observeSize(element, update)
    return () => {
      element.removeEventListener('scroll', update)
      stopObserving()
    }
  }, [ref, axis, contentKey])

  const direction = axis === 'x' ? 'right' : 'bottom'
  const edge = (faded: boolean) => (faded ? 'transparent' : '#000')
  const mask = `linear-gradient(to ${direction}, ${edge(hidden.before)} 0, #000 ${FADE}, #000 calc(100% - ${FADE}), ${edge(hidden.after)} 100%)`
  return { maskImage: mask, WebkitMaskImage: mask }
}
