import { terminalOutput } from '@/features/terminal/data'
import { clampRect, DEFAULT_SIZE, EDGE, loadRect, type Bounds, type Rect } from '@/features/terminal/rect'
import { TerminalWindow } from '@/features/terminal/TerminalWindow'
import { useDismiss } from '@/shared/lib/useDismiss'
import { IconButton } from '@/shared/ui/IconButton'
import { SquareTerminal } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'

const GAP = 6

export function TerminalButton() {
  const [open, setOpen] = useState(false)
  const [rect, setRect] = useState<Rect | null>(null)
  const [lines, setLines] = useState<string[]>([])
  const buttonRef = useRef<HTMLDivElement>(null)
  const windowRef = useRef<HTMLDivElement>(null)
  useDismiss(open, [windowRef, buttonRef], () => setOpen(false))

  const bounds = (): Bounds => {
    const header = buttonRef.current?.closest('header')
    const app = header?.parentElement?.getBoundingClientRect() ?? document.body.getBoundingClientRect()
    const top = header?.getBoundingClientRect().bottom ?? app.top
    return { left: app.left + EDGE, top: top + GAP, right: app.right - EDGE, bottom: app.bottom - EDGE }
  }

  const toggle = () => {
    const button = buttonRef.current?.getBoundingClientRect()
    if (!button) return
    const underButton = {
      ...DEFAULT_SIZE,
      top: button.bottom + GAP,
      left: button.right - DEFAULT_SIZE.width,
    }
    setRect(clampRect(loadRect() ?? underButton, bounds()))
    setOpen((on) => !on)
  }

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const command = (event.metaKey || event.ctrlKey) && !event.shiftKey && !event.altKey
      if (!command || event.key.toLowerCase() !== 't') return
      event.preventDefault()
      toggle()
    }
    document.addEventListener('keydown', onKeyDown)
    return () => document.removeEventListener('keydown', onKeyDown)
  }, [])

  const run = (command: string) => {
    if (command === 'clear') return setLines([])
    setLines([...lines, `$ ${command}`, ...(terminalOutput[command] ?? [])])
  }

  return (
    <div ref={buttonRef} className="relative flex shrink-0">
      <IconButton size="icon-sm" label="Terminal" active={open} aria-expanded={open} onClick={toggle}>
        <SquareTerminal />
      </IconButton>
      {open && rect && (
        <TerminalWindow
          ref={windowRef}
          rect={rect}
          bounds={bounds}
          lines={lines}
          onRect={setRect}
          onRun={run}
          onClose={() => setOpen(false)}
        />
      )}
    </div>
  )
}
