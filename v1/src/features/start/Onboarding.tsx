import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { ONBOARDING_STEPS } from '@/features/start/onboardingSteps'
import { cn } from '@/shared/lib/cn'
import { Button } from '@/shared/ui/Button'
import { ArrowLeft, ArrowRight, Check } from 'lucide-react'

export function Onboarding() {
  const dispatch = useAppDispatch()
  const step = useAppSelector((state) => state.ui.onboarding)
  if (step === null) return null

  const Step = ONBOARDING_STEPS[step]
  const last = step === ONBOARDING_STEPS.length - 1
  const goTo = (next: number | null) => dispatch(uiActions.setOnboarding(next))

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/45">
      <section
        role="dialog"
        aria-modal="true"
        aria-label="Get started"
        className="flex w-[560px] flex-col overflow-hidden rounded-[14px] border border-border-strong bg-card text-[13px] shadow-[0_25px_50px_-12px_rgba(0,0,0,.5)]"
      >
        <Step />
        <footer className="mt-6 flex h-[60px] items-center gap-2 border-t border-border pl-8 pr-5">
          <span className="flex flex-1 gap-1.5" aria-label={`Step ${step + 1} of ${ONBOARDING_STEPS.length}`}>
            {ONBOARDING_STEPS.map((_, index) => (
              <span
                key={index}
                className={cn(
                  'h-1.5 rounded-[3px]',
                  index === step ? 'w-[18px] bg-foreground' : 'w-1.5 bg-muted-foreground/40',
                )}
              />
            ))}
          </span>
          {step > 0 && (
            <Button variant="ghost" onClick={() => goTo(step - 1)}>
              <ArrowLeft />
              Back
            </Button>
          )}
          {last ? (
            <Button onClick={() => goTo(null)}>
              <Check />
              Start
            </Button>
          ) : (
            <Button onClick={() => goTo(step + 1)}>
              Continue
              <ArrowRight />
            </Button>
          )}
        </footer>
      </section>
    </div>
  )
}
