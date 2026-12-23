import { Rows3, type LucideIcon } from 'lucide-react'

export const SPECIAL_ITEMS: Record<string, { title: string; Icon: LucideIcon; className: string }> = {
  changes: { title: 'Changes', Icon: Rows3, className: 'text-modified' },
}

export const itemName = (id: string) => SPECIAL_ITEMS[id]?.title ?? id.split('/').pop()!

export const itemFolder = (id: string) => (SPECIAL_ITEMS[id] ? '' : id.split('/').slice(0, -1).join('/'))
