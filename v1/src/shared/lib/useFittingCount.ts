import { observeSize } from '@/shared/lib/observeSize'
import { useLayoutEffect, useState, type RefObject } from 'react'

export function useFittingCount(ref: RefObject<HTMLElement | null>, contentKey: string) {
  const [count, setCount] = useState(Infinity)
  useLayoutEffect(() => {
    const element = ref.current
    if (!element) return
    const measure = () => {
      const children = Array.from(element.children) as HTMLElement[]
      const firstHidden = children.findIndex(
        (child) => child.offsetLeft + child.offsetWidth > element.clientWidth,
      )
      setCount(firstHidden === -1 ? children.length : firstHidden)
    }
    measure()
    return observeSize(element, measure)
  }, [ref, contentKey])
  return count
}
