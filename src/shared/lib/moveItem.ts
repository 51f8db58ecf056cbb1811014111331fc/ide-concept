export function moveItem(list: { id: string }[], { from, to }: { from: string; to: string }) {
  const fromIndex = list.findIndex(({ id }) => id === from)
  const toIndex = list.findIndex(({ id }) => id === to)
  if (fromIndex < 0 || toIndex < 0) return
  const [item] = list.splice(fromIndex, 1)
  list.splice(toIndex, 0, item)
}
