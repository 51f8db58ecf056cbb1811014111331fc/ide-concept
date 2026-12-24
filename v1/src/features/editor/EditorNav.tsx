import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { FileTabs } from '@/features/editor/FileTabs'
import { editorActions } from '@/features/editor/slice'
import { IconButton } from '@/shared/ui/IconButton'
import { ArrowLeft, ArrowRight, PanelLeft } from 'lucide-react'

export function EditorNav() {
  const dispatch = useAppDispatch()
  const { history, historyIndex } = useAppSelector((state) => state.editor)
  const treeOpen = useAppSelector((state) => state.ui.treeOpen)
  const tabs = useAppSelector((state) => state.editor.tabs).map((t) => t.id)
  return (
    <div className="@container relative shrink-0 border-b border-border bg-panel">
      <div className="flex h-10 items-center gap-1 px-2">
        {!treeOpen && (
          <IconButton
            size="icon-sm"
            label="Show project tree"
            onClick={() => dispatch(uiActions.toggleTree())}
          >
            <PanelLeft />
          </IconButton>
        )}
        <IconButton
          size="icon-sm"
          label="Back"
          disabled={historyIndex === 0}
          onClick={() => dispatch(editorActions.back())}
        >
          <ArrowLeft />
        </IconButton>
        <IconButton
          size="icon-sm"
          label="Forward"
          disabled={historyIndex >= history.length - 1}
          onClick={() => dispatch(editorActions.forward())}
        >
          <ArrowRight />
        </IconButton>
        <span className="mx-0.5 h-4 w-px bg-border-strong" aria-hidden="true" />
        <FileTabs ids={tabs} />
      </div>
    </div>
  )
}
