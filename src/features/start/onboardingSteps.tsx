import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { MODELS, PERMISSIONS } from '@/features/chat/options'
import { sessionActions } from '@/features/chat/slice'
import { Choice } from '@/features/start/Choice'
import { cn } from '@/shared/lib/cn'
import { Logo } from '@/shared/ui/Logo'
import { Check, SquareTerminal } from 'lucide-react'
import type { ReactNode } from 'react'

const MODEL_INFO: Record<string, { hint: string; tag: 'Free' | 'Paid' | 'Local' }> = {
  'DeepSeek V4.1 Flash Free': { hint: 'OpenCode · fast · prompts not stored', tag: 'Free' },
  'Claude Opus 5.5': { hint: 'Anthropic · your API key', tag: 'Paid' },
  'Claude Sonnet 5.5': { hint: 'Anthropic · your API key', tag: 'Paid' },
  'Claude Haiku 5.5': { hint: 'Anthropic · your API key', tag: 'Paid' },
  'GPT-5': { hint: 'OpenAI · your API key', tag: 'Paid' },
  'Local · qwen3-coder': { hint: 'Ollama on this Mac', tag: 'Local' },
}

function StepText({ title, children }: { title: string; children: ReactNode }) {
  return (
    <>
      <h2 className="m-0 text-[20px] font-semibold">{title}</h2>
      <p className="m-0 text-[14px] leading-[1.55] text-muted-foreground">{children}</p>
    </>
  )
}

interface InfoRowProps {
  icon: ReactNode
  title: string
  hint: ReactNode
  done?: boolean
}

function InfoRow({ icon, title, hint, done }: InfoRowProps) {
  return (
    <div className="flex h-[52px] items-center gap-3 px-3.5">
      <span
        className={cn(
          'flex size-[22px] shrink-0 items-center justify-center rounded-full [&_svg]:size-3',
          done ? 'bg-success/12 text-success' : 'bg-muted text-muted-foreground',
        )}
      >
        {icon}
      </span>
      <span className="flex flex-col gap-0.5">
        <span className="font-medium">{title}</span>
        <span className="text-[12px] text-muted-foreground">{hint}</span>
      </span>
    </div>
  )
}

function WelcomeStep() {
  return (
    <>
      <div className="flex flex-col gap-3.5 px-8 pb-6 pt-8">
        <Logo size={48} className="text-primary" />
        <StepText title="Welcome">
          The agent works inside your project. Tell it what to change; it reads your code, edits files and
          runs commands, and you review and commit what it did.
        </StepText>
      </div>
      <div className="mx-8 flex flex-col divide-y divide-border rounded-[10px] border border-border-strong">
        <InfoRow
          done
          icon={<Check strokeWidth={3} />}
          title="OpenCode is installed"
          hint="The agent runs through OpenCode 1.19.3"
        />
        <InfoRow
          icon={<SquareTerminal strokeWidth={2.4} />}
          title="Open projects from a terminal"
          hint={
            <>
              <code className="font-mono">ide .</code> or <code className="font-mono">ide ~/code/app</code>
            </>
          }
        />
      </div>
    </>
  )
}

function ModelStep() {
  const dispatch = useAppDispatch()
  const current = useAppSelector((state) => state.session.composer.model)
  return (
    <>
      <div className="flex flex-col gap-2.5 px-8 pb-4 pt-[30px]">
        <StepText title="Choose a model">
          These come from OpenCode. The free one works without an account. You can switch any time in Session
          settings.
        </StepText>
      </div>
      <div
        role="radiogroup"
        aria-label="Model"
        className="mx-6 flex max-h-[280px] flex-col gap-1 overflow-y-auto scrollbar-thin"
      >
        {MODELS.map((model) => (
          <Choice
            key={model}
            on={current === model}
            title={model}
            hint={MODEL_INFO[model].hint}
            tag={MODEL_INFO[model].tag}
            onClick={() => dispatch(sessionActions.setComposer({ model }))}
          />
        ))}
      </div>
      <p className="mx-8 mb-0 mt-3.5 text-[12px] leading-[1.5] text-muted-foreground">
        Models from other providers appear here once you add their API key to OpenCode.
      </p>
    </>
  )
}

function PermissionStep() {
  const dispatch = useAppDispatch()
  const current = useAppSelector((state) => state.session.composer.permissionMode)
  return (
    <>
      <div className="flex flex-col gap-2.5 px-8 pb-[18px] pt-8">
        <StepText title="What may the agent do without asking?">
          You can change this for any session in Session settings.
        </StepText>
      </div>
      <div role="radiogroup" aria-label="Permissions" className="mx-6 flex flex-col gap-1">
        {PERMISSIONS.map(({ name, hint }) => (
          <Choice
            key={name}
            on={current === name}
            title={name}
            hint={name === 'Ask first' ? `${hint}. Best to start with.` : hint}
            onClick={() => dispatch(sessionActions.setComposer({ permissionMode: name }))}
          />
        ))}
      </div>
      <p className="mx-8 mb-0 mt-[18px] text-[12px] leading-[1.5] text-muted-foreground">
        Your agents and skills are saved with OpenCode: personal ones in{' '}
        <code className="font-mono text-foreground">~/.config/opencode</code>, project ones in the project's{' '}
        <code className="font-mono text-foreground">.opencode</code> folder.
      </p>
    </>
  )
}

export const ONBOARDING_STEPS = [WelcomeStep, ModelStep, PermissionStep]
