import type * as React from 'react'

export function InlineCode({ children }: { children: React.ReactNode }) {
  return <code className="rounded bg-code px-1 py-px font-mono text-[12.5px]">{children}</code>
}
