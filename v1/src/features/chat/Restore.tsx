import { Button } from '@/shared/ui/Button'
import { RotateCcw, Undo2, X } from 'lucide-react'

export function RestoredNotice({ onUndo }: { onUndo: () => void }) {
  return (
    <div role="status" className="flex items-center gap-2.5 rounded-xl bg-info/10 px-3.5 py-2 text-[13px]">
      <RotateCcw className="size-3.5 shrink-0 text-info" />
      <span className="flex-1">Files are back to before this message. The later messages are hidden.</span>
      <Button size="xs" variant="outline" className="bg-card" onClick={onUndo}>
        <Undo2 />
        Bring them back
      </Button>
    </div>
  )
}

export function RestoreDialog({ onCancel, onRestore }: { onCancel: () => void; onRestore: () => void }) {
  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/45"
      onMouseDown={(event) => event.target === event.currentTarget && onCancel()}
    >
      <section
        role="dialog"
        aria-modal="true"
        aria-label="Restore files"
        className="flex w-[420px] flex-col gap-3.5 rounded-xl border border-border-strong bg-popover p-5 text-[13px] leading-normal shadow-[0_25px_50px_-12px_rgba(0,0,0,.5)]"
      >
        <span className="text-[15px] font-semibold">Restore files to before this message?</span>
        <ul className="m-0 flex list-none flex-col gap-2 p-0 text-muted-foreground">
          <li>
            <span className="text-foreground">src/todos.ts</span> and{' '}
            <span className="text-foreground">src/ui/item.ts</span> go back to how they were
          </li>
          <li>
            <span className="text-foreground">test/todos.test.ts</span> is removed
          </li>
          <li>Later messages are hidden. You can bring them back until you send a new message.</li>
          <li>Changes you made yourself since then are kept.</li>
        </ul>
        <div className="flex justify-end gap-2">
          <Button variant="ghost" onClick={onCancel}>
            <X />
            Cancel
          </Button>
          <Button onClick={onRestore}>
            <RotateCcw />
            Restore files
          </Button>
        </div>
      </section>
    </div>
  )
}
