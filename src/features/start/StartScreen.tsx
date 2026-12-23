import { useAppDispatch, useAppSelector } from '@/app/hooks'
import { uiActions } from '@/app/uiSlice'
import { sampleProjects } from '@/features/agents/data'
import { cn } from '@/shared/lib/cn'
import { Button } from '@/shared/ui/Button'
import { IconButton } from '@/shared/ui/IconButton'
import { Logo } from '@/shared/ui/Logo'
import { FolderOpen, FolderPlus, X } from 'lucide-react'
import { useState } from 'react'

const RECENT_AGE: Record<string, string> = {
  'todo-app': '2 hours ago',
  'weather-app': 'Yesterday',
  portfolio: '3 days ago',
}

export function StartScreen() {
  const dispatch = useAppDispatch()
  const model = useAppSelector((state) => state.session.composer.model)
  const [recent, setRecent] = useState(sampleProjects)
  const open = () => dispatch(uiActions.openProject())
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <main className="flex flex-1 flex-col items-center justify-center gap-9 pb-10">
        <div className="flex flex-col items-center gap-3.5">
          <Logo size={72} className="text-primary" />
          <h1 className="m-0 text-[26px] font-semibold tracking-[-0.01em]">Welcome back</h1>
          <p className="m-0 text-[14px] text-muted-foreground">Open a project to get started.</p>
        </div>
        <div className="flex gap-2">
          <Button onClick={open}>
            <FolderOpen />
            Open folder
          </Button>
          <Button variant="outline">
            <FolderPlus />
            Clone from GitHub
          </Button>
        </div>
        <section aria-label="Recent projects" className="flex w-[560px] flex-col gap-1.5">
          <div className="px-2.5 text-[12px] font-medium text-muted-foreground">Recent projects</div>
          {recent.length === 0 ? (
            <p className="m-0 rounded-[10px] border border-border-strong bg-card px-3.5 py-4 text-[13px] text-muted-foreground">
              Projects you open show up here.
            </p>
          ) : (
            <div className="flex flex-col rounded-[10px] border border-border-strong bg-card p-1">
              {recent.map((p) => (
                <div
                  key={p.name}
                  className="group relative flex h-11 items-center rounded-[7px] hover:bg-accent"
                >
                  <button
                    onClick={open}
                    className="flex h-full min-w-0 flex-1 cursor-pointer items-center gap-3 rounded-[7px] px-2.5 pr-10 text-left text-[13px]"
                  >
                    <FolderOpen className="size-[15px] shrink-0 text-muted-foreground" />
                    <span className="font-medium">{p.name}</span>
                    <span className="min-w-0 flex-1 truncate font-mono text-[12px] text-muted-foreground">
                      {p.path}
                    </span>
                    <span className="text-[12px] text-muted-foreground">
                      {RECENT_AGE[p.name] ?? 'Last week'}
                    </span>
                  </button>
                  <IconButton
                    size="icon-xs"
                    label={`Remove ${p.name} from recent projects`}
                    onClick={() => setRecent(recent.filter((x) => x.name !== p.name))}
                    className={cn(
                      'absolute right-2 opacity-0 group-hover:opacity-100 focus-visible:opacity-100',
                    )}
                  >
                    <X />
                  </IconButton>
                </div>
              ))}
            </div>
          )}
        </section>
        <p className="m-0 flex items-center gap-2 text-[12.5px] text-muted-foreground">
          From a terminal:
          <code className="rounded-[5px] border border-border-strong bg-code px-1.5 py-0.5 font-mono text-[12px] text-foreground">
            ide .
          </code>
        </p>
      </main>
      <footer className="flex h-8 shrink-0 items-center justify-center gap-1.5 text-[12px] text-muted-foreground">
        <span aria-hidden="true" className="size-1.5 rounded-full bg-success" />
        OpenCode 1.19.3 · Default model: {model}
      </footer>
    </div>
  )
}
