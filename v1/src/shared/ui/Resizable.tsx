import { cn } from '@/shared/lib/cn'
import type * as React from 'react'
import * as ResizablePrimitive from 'react-resizable-panels'

export function ResizablePanelGroup({
  className,
  ...props
}: React.ComponentProps<typeof ResizablePrimitive.PanelGroup>) {
  return (
    <ResizablePrimitive.PanelGroup
      className={cn('flex h-full w-full data-[panel-group-direction=vertical]:flex-col', className)}
      {...props}
    />
  )
}

export const ResizablePanel = ResizablePrimitive.Panel

export function ResizableHandle({
  className,
  ...props
}: React.ComponentProps<typeof ResizablePrimitive.PanelResizeHandle>) {
  return (
    <ResizablePrimitive.PanelResizeHandle
      className={cn(
        'relative flex w-px shrink-0 items-center justify-center bg-border outline-none transition-colors',
        'after:absolute after:inset-y-0 after:left-1/2 after:w-2 after:-translate-x-1/2',
        'hover:bg-ring data-[resize-handle-state=drag]:bg-ring data-[resize-handle-state=drag]:w-0.5 focus-visible:bg-ring',
        'data-[panel-group-direction=vertical]:h-px data-[panel-group-direction=vertical]:w-full data-[panel-group-direction=vertical]:after:left-0 data-[panel-group-direction=vertical]:after:h-2 data-[panel-group-direction=vertical]:after:w-full data-[panel-group-direction=vertical]:after:-translate-y-1/2 data-[panel-group-direction=vertical]:after:translate-x-0 data-[panel-group-direction=vertical]:data-[resize-handle-state=drag]:h-0.5',
        'group',
        className,
      )}
      {...props}
    >
      <div
        aria-hidden="true"
        className="z-10 h-8 w-1 shrink-0 rounded-full bg-border-strong transition-[background-color,height] duration-150 group-hover:h-12 group-hover:bg-ring group-data-[resize-handle-state=drag]:h-12 group-data-[resize-handle-state=drag]:bg-ring group-data-[panel-group-direction=vertical]:h-1 group-data-[panel-group-direction=vertical]:w-8"
      />
    </ResizablePrimitive.PanelResizeHandle>
  )
}
