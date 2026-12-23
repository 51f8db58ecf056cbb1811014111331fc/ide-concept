import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { AddMenu } from '@/features/chat/AddMenu'
import { isRunning, whyBlocked } from '@/features/chat/selectors'
import { SkillPicker } from '@/features/chat/SkillPicker'
import { sessionActions } from '@/features/chat/slice'
import { cn } from '@/shared/lib/cn'
import { Button } from '@/shared/ui/Button'
import { Textarea } from '@/shared/ui/Textarea'
import { CornerDownLeft, ScrollText } from 'lucide-react'
import { useState, type KeyboardEvent } from 'react'

const SKILL_QUERY = /(?:^|\s)\/([\w-]*)$/

export function Composer() {
  const dispatch = useAppDispatch()
  const { text, skill } = useAppSelector((state) => state.session.composer)
  const skills = useAppSelector((state) => state.skills.list)
  const running = useAppSelector((state) => isRunning(state) && state.ui.modelStatus === 'ok')
  const blocked = useAppSelector(whyBlocked)
  const [picked, setPicked] = useState(0)
  const [dismissedText, setDismissedText] = useState<string | null>(null)

  const skillQuery = skill || dismissedText === text ? undefined : text.match(SKILL_QUERY)?.[1]
  const matches =
    skillQuery === undefined ? [] : skills.filter(({ on, name }) => on && name.startsWith(skillQuery))
  const current = Math.min(picked, matches.length - 1)
  const hasText = !!text.trim()

  const set = (patch: Parameters<typeof sessionActions.setComposer>[0]) =>
    dispatch(sessionActions.setComposer(patch))
  const chooseSkill = (name: string) => {
    set({ text: text.replace(/\/[\w-]*$/, ''), skill: name })
    setPicked(0)
  }
  const send = () => {
    dispatch(sessionActions.send(skill ? `/${skill} ${text}` : text))
    set({ text: '', skill: null })
  }
  const queue = () => {
    dispatch(sessionActions.queue(text))
    set({ text: '' })
  }

  const pickerKeys: Record<string, () => void> = {
    ArrowDown: () => setPicked((current + 1) % matches.length),
    ArrowUp: () => setPicked((current + matches.length - 1) % matches.length),
    Enter: () => chooseSkill(matches[current].name),
    Tab: () => chooseSkill(matches[current].name),
    Escape: () => setDismissedText(text),
  }
  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    if (matches.length && pickerKeys[event.key]) {
      event.preventDefault()
      pickerKeys[event.key]()
    }
    const { selectionStart, selectionEnd } = event.currentTarget
    if (event.key === 'Backspace' && skill && selectionStart === 0 && selectionEnd === 0) set({ skill: null })
  }

  return (
    <div className="shrink-0 px-4 pb-3">
      <div className="relative mx-auto max-w-[720px]">
        {matches.length > 0 && (
          <SkillPicker skills={matches} current={current} onHover={setPicked} onChoose={chooseSkill} />
        )}
        <div
          aria-disabled={!!blocked || undefined}
          className={cn(
            'flex items-end gap-1 rounded-2xl border border-border-strong bg-card px-2 py-2 focus-within:border-ring',
            blocked && 'pointer-events-none opacity-55',
          )}
        >
          {!running && <AddMenu onSkill={() => set({ text: `${text}/` })} />}
          {skill && (
            <span className="mb-0.5 ml-1 flex h-6 shrink-0 items-center gap-1 rounded-md bg-info/10 pl-1.5 pr-2 text-[12.5px] font-medium text-info ring-1 ring-inset ring-info/30">
              <ScrollText className="size-3.5" />
              {skill}
            </span>
          )}
          <Textarea
            onKeyDown={onKeyDown}
            aria-label="Message the agent"
            rows={1}
            value={text}
            onChange={(event) => set({ text: event.target.value })}
            disabled={!!blocked}
            placeholder={blocked ?? (running ? 'Reply' : 'Type / for commands')}
            className={cn(
              'field-sizing-content max-h-40 min-h-7 flex-1 py-0.5 text-[15px] leading-6',
              running ? 'px-2.5' : 'px-1.5',
            )}
          />
          {running && hasText && (
            <>
              <Button size="sm" variant="secondary" onClick={queue}>
                Queue
              </Button>
              <Button size="sm" className="rounded-lg" onClick={() => set({ text: '' })}>
                Steer now
              </Button>
            </>
          )}
          {running ? (
            <Button
              size="icon-sm"
              variant="ghost"
              aria-label="Stop the agent"
              className="shrink-0"
              onClick={() => dispatch(sessionActions.stop())}
            >
              <span className="size-4 rounded-[4px] bg-foreground" />
            </Button>
          ) : (
            <Button
              size="icon-sm"
              variant="ghost"
              aria-label="Send"
              disabled={!hasText && !skill}
              className="shrink-0 text-foreground [&_svg]:size-5"
              onClick={send}
            >
              <CornerDownLeft />
            </Button>
          )}
        </div>
      </div>
    </div>
  )
}
