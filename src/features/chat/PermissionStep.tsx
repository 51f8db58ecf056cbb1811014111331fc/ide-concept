import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { sessionActions } from '@/features/chat/slice'
import { Step, StepGroup } from '@/features/chat/StepGroup'
import { Button } from '@/shared/ui/Button'

const COMMAND = 'npm test'
const OUTPUT = ' ✓ todos.test.ts (1)\n Tests  1 passed   212ms'

export function PermissionStep() {
  const dispatch = useAppDispatch()
  const permission = useAppSelector((state) => state.session.permission)

  if (permission)
    return (
      <StepGroup id="run" summary={permission === 'deny' ? 'Command denied' : 'Ran the tests · 1 passed'}>
        <Step verb="Bash">
          <div className="flex flex-col gap-1.5">
            <pre className="m-0 overflow-x-auto rounded-lg bg-code px-2.5 py-1.5 font-mono text-[12.5px] scrollbar-thin">
              {COMMAND}
            </pre>
            {permission !== 'deny' && (
              <pre className="m-0 font-mono text-[12.5px] leading-5 text-muted-foreground">{OUTPUT}</pre>
            )}
          </div>
        </Step>
      </StepGroup>
    )

  return (
    <div className="flex flex-col gap-3 rounded-xl border border-border-strong bg-card p-3.5">
      <span className="text-[14px]">Allow the agent to run this command?</span>
      <pre className="m-0 overflow-x-auto rounded-lg bg-background px-3 py-2 font-mono text-[12.5px] scrollbar-thin">
        {COMMAND}
      </pre>
      <div className="flex flex-wrap gap-1.5">
        <Button size="sm" onClick={() => dispatch(sessionActions.answerPermission('once'))}>
          Allow once
        </Button>
        <Button
          size="sm"
          variant="secondary"
          onClick={() => dispatch(sessionActions.answerPermission('always'))}
        >
          Always allow
        </Button>
        <Button size="sm" variant="ghost" onClick={() => dispatch(sessionActions.answerPermission('deny'))}>
          Deny
        </Button>
      </div>
    </div>
  )
}
