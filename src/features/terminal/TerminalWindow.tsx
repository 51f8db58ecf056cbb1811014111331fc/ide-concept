import { project } from '@/features/terminal/data'
import { OutputLine, Prompt } from '@/features/terminal/OutputLine'
import { clampRect, saveRect, type Bounds, type Rect } from '@/features/terminal/rect'
import { trackPointer } from '@/shared/lib/trackPointer'
import { useEdgeFade } from '@/shared/lib/useEdgeFade'
import { IconButton } from '@/shared/ui/IconButton'
import { X } from 'lucide-react'
import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent, type RefObject } from 'react'

interface TerminalWindowProps {
  ref: RefObject<HTMLDivElement | null>
  rect: Rect
  bounds: () => Bounds
  lines: string[]
  onRect: (rect: Rect) => void
  onRun: (command: string) => void
  onClose: () => void
}

type Resize = (from: Rect, dx: number, dy: number) => Rect

const move: Resize = (from, dx, dy) => ({ ...from, left: from.left + dx, top: from.top + dy })
const resize: Resize = (from, dx, dy) => ({ ...from, width: from.width + dx, height: from.height + dy })

export function TerminalWindow({ ref, rect, bounds, lines, onRect, onRun, onClose }: TerminalWindowProps) {
  const [command, setCommand] = useState('')
  const inputRef = useRef<HTMLInputElement>(null)
  const outputRef = useRef<HTMLDivElement>(null)
  const fade = useEdgeFade(outputRef, 'y', `${lines.length}`)

  useEffect(() => {
    inputRef.current?.focus()
    outputRef.current?.scrollTo({ top: outputRef.current.scrollHeight })
  }, [lines.length])

  const startDrag = (event: PointerEvent, change: Resize) => {
    event.preventDefault()
    const { clientX, clientY } = event
    const limits = bounds()
    let last = rect
    trackPointer(
      (moved) => {
        last = clampRect(change(rect, moved.clientX - clientX, moved.clientY - clientY), limits)
        onRect(last)
      },
      () => saveRect(last),
    )
  }

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== 'Enter') return
    onRun(command.trim())
    setCommand('')
  }

  return (
    <div
      ref={ref}
      role="dialog"
      aria-label="Terminal"
      style={rect}
      className="fixed z-50 flex flex-col overflow-hidden rounded-[14px] border border-border-strong bg-popover text-foreground shadow-[0_30px_80px_-20px_rgba(0,0,0,.55)]"
    >
      <div
        aria-label="Move terminal"
        onPointerDown={(event) => startDrag(event, move)}
        className="group/grip absolute inset-x-0 top-0 z-10 flex h-2.5 cursor-grab justify-center pt-1 active:cursor-grabbing"
      >
        <span
          aria-hidden="true"
          className="h-1 w-9 rounded-full bg-border-strong transition-colors group-hover/grip:bg-muted-foreground"
        />
      </div>
      <IconButton
        size="icon-xs"
        label="Close terminal"
        onClick={onClose}
        className="absolute right-2 top-2 z-10"
      >
        <X />
      </IconButton>
      <div
        ref={outputRef}
        style={fade}
        role="log"
        aria-label={`Terminal in ${project.path}`}
        onClick={() => inputRef.current?.focus()}
        onPointerDown={(event) => event.target === event.currentTarget && startDrag(event, move)}
        className="min-h-0 flex-1 cursor-text overflow-y-auto py-3 pl-4 pr-10 font-mono text-[12.5px] leading-[19px] scrollbar-thin"
      >
        {lines.map((line, index) => (
          <OutputLine key={index} line={line} />
        ))}
        <div className="flex items-center gap-2">
          <span className="shrink-0 whitespace-pre">
            <Prompt />
          </span>
          <input
            ref={inputRef}
            value={command}
            onChange={(event) => setCommand(event.target.value)}
            onKeyDown={onKeyDown}
            aria-label={`Command in ${project.path}`}
            spellCheck={false}
            className="min-w-0 flex-1 bg-transparent font-mono text-[12.5px] text-foreground caret-foreground outline-none"
          />
        </div>
      </div>
      <div
        aria-label="Resize terminal"
        onPointerDown={(event) => startDrag(event, resize)}
        className="absolute bottom-0 right-0 flex size-5 cursor-nwse-resize items-end justify-end p-[3px] text-border-strong hover:text-muted-foreground"
      >
        <svg
          viewBox="0 0 12 12"
          className="size-3"
          aria-hidden="true"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
        >
          <path d="M10 3v1a6 6 0 0 1-6 6H3" />
        </svg>
      </div>
    </div>
  )
}
