export function observeSize(element: HTMLElement, onChange: () => void) {
  const observer = new ResizeObserver(onChange)
  observer.observe(element)
  for (const child of element.children) observer.observe(child)
  return () => observer.disconnect()
}
