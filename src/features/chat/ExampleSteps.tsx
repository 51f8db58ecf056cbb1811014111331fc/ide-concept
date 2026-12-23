import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { Step, StepGroup } from '@/features/chat/StepGroup'
import { editorActions } from '@/features/editor/slice'
import { cn } from '@/shared/lib/cn'
import { Highlight } from '@/shared/ui/Highlight'
import type { ReactNode } from 'react'

const READ_FILES = ['src/todos.ts', 'src/storage.ts', 'src/ui/item.ts', 'src/ui/list.ts']

const ADDED_LINES = ['export function toggle(todo: Todo) {', '  todo.done = !todo.done', '  save(todos)', '}']

const TASKS = [
  'Find where todos are saved',
  'Add toggle()',
  'Mark a todo when clicked',
  'Write a test',
  'Run the tests',
]

export function ExampleSteps() {
  return (
    <>
      <StepGroup id="explore" summary="Read the code · 4 files">
        {READ_FILES.map((path) => (
          <Step key={path} verb="Read">
            <FileLink path={path} />
          </Step>
        ))}
      </StepGroup>
      <StepGroup id="edit" summary={<EditSummary />}>
        <Step verb="Edit">
          <EditedFile />
        </Step>
        <Step verb="Write">
          <FileLink path="test/todos.test.ts" />
        </Step>
      </StepGroup>
      <TaskList />
    </>
  )
}

function EditSummary(): ReactNode {
  return (
    <>
      Edited 2 files <span className="text-added">+11</span> <span className="text-deleted">−4</span>, added a
      test
    </>
  )
}

function EditedFile() {
  const dispatch = useAppDispatch()
  return (
    <div className="flex flex-col gap-1.5">
      <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
        <FileLink path="src/todos.ts" />
        <button
          onClick={() => dispatch(editorActions.openSpecial('changes'))}
          className="cursor-pointer text-[12.5px] text-muted-foreground hover:text-foreground"
        >
          Review diff ›
        </button>
      </span>
      <div className="overflow-x-auto rounded-lg border border-border bg-code py-1.5 font-mono text-[12.5px] leading-5 scrollbar-thin">
        {ADDED_LINES.map((line) => (
          <div key={line} className="flex bg-vc-added/15">
            <span className="w-6 shrink-0 text-center text-added">+</span>
            <span className="whitespace-pre pr-3">
              <Highlight code={line} />
            </span>
          </div>
        ))}
      </div>
    </div>
  )
}

function TaskList() {
  const running = useAppSelector((state) => state.session.running)
  const doneCount = running ? TASKS.length - 1 : TASKS.length
  return (
    <StepGroup id="todos" summary={`Updated todos · ${doneCount} of ${TASKS.length} done`}>
      {TASKS.map((task, index) => {
        const done = index < doneCount
        return (
          <span
            key={task}
            className={cn(
              'flex items-center gap-2 text-[13.5px]',
              done && 'text-muted-foreground line-through',
            )}
          >
            <span
              className={cn(
                'size-3.5 shrink-0 rounded-[4px] border-[1.5px]',
                done ? 'border-success bg-success' : 'border-primary',
              )}
            />
            {task}
          </span>
        )
      })}
    </StepGroup>
  )
}

function FileLink({ path }: { path: string }) {
  const dispatch = useAppDispatch()
  return (
    <button
      onClick={() => dispatch(editorActions.openFile(path))}
      className="cursor-pointer rounded bg-code px-1.5 py-px text-left font-mono text-[12.5px] hover:text-info"
    >
      {path}
    </button>
  )
}
