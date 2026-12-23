import { SPECIAL_ITEMS } from '@/features/editor/items'
import { cn } from '@/shared/lib/cn'
import { FileIcon } from '@/shared/ui/FileIcon'

export function ItemIcon({ id }: { id: string }) {
  const special = SPECIAL_ITEMS[id]
  if (!special) return <FileIcon name={id} />
  return <special.Icon className={cn('size-3.5 shrink-0', special.className)} />
}
