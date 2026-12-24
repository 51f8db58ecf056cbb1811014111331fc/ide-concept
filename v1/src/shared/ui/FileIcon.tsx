import { cn } from '@/shared/lib/cn'

const TYPESCRIPT = { label: 'TS', color: 'bg-[#3178c6] text-white' }
const OTHER = { label: '·', color: 'text-muted-foreground' }
const FILE_TYPES: Record<string, { label: string; color: string }> = {
  ts: TYPESCRIPT,
  tsx: TYPESCRIPT,
  json: { label: '{}', color: 'text-warning' },
  md: { label: 'M↓', color: 'text-muted-foreground' },
}

export function FileIcon({ name, className }: { name: string; className?: string }) {
  const { label, color } = FILE_TYPES[name.split('.').pop()!] ?? OTHER
  return (
    <span
      className={cn(
        'inline-flex size-3.5 shrink-0 items-center justify-center rounded-[3px] font-mono text-[7.5px] font-bold leading-none',
        color,
        className,
      )}
    >
      {label}
    </span>
  )
}
