import { useAppSelector } from '@/app/hooks'
import { ChangesMenu } from '@/features/git/ChangesMenu'
import { NoGitCrumb } from '@/features/git/NoGitCrumb'
import { SearchButton } from '@/features/search/SearchButton'
import { ProjectsMenu } from '@/features/title-bar/ProjectsMenu'
import { WorktreesMenu } from '@/features/title-bar/WorktreesMenu'
import { ChevronDown, FolderOpen, GitBranch, type LucideIcon } from 'lucide-react'
import type { ComponentProps } from 'react'

interface CrumbProps extends ComponentProps<'button'> {
  Icon: LucideIcon
}

function Crumb({ Icon, children, ...props }: CrumbProps) {
  return (
    <button
      className="flex h-full min-w-0 shrink cursor-pointer items-center gap-1.5 rounded-md px-2 hover:bg-accent"
      {...props}
    >
      <Icon className="size-3.5 shrink-0 text-muted-foreground" />
      {children}
      <ChevronDown className="size-3.5 shrink-0 text-muted-foreground" />
    </button>
  )
}

export function ProjectBar() {
  const { connection, gitRepo } = useAppSelector((state) => state.ui)
  return (
    <div className="flex h-7 min-w-0 items-center gap-0.5 rounded-lg border border-border-strong bg-background/50 px-0.5 text-[13px]">
      <ProjectsMenu>
        <Crumb Icon={FolderOpen}>
          <span className="truncate">todo-app</span>
          {connection === 'starting' && (
            <span role="status" className="flex shrink-0 items-center gap-1.5 text-muted-foreground">
              <span aria-hidden="true" className="size-1.5 animate-pulse rounded-full bg-primary" />
              Starting OpenCode…
            </span>
          )}
        </Crumb>
      </ProjectsMenu>
      <span className="shrink-0 text-muted-foreground/60">/</span>
      {gitRepo ? (
        <>
          <WorktreesMenu>
            <Crumb Icon={GitBranch}>
              <span className="truncate">mark-done</span>
            </Crumb>
          </WorktreesMenu>
          <ChangesMenu />
        </>
      ) : (
        <NoGitCrumb />
      )}
      <span className="mx-0.5 h-4 w-px shrink-0 bg-border-strong" aria-hidden="true" />
      <SearchButton />
    </div>
  )
}
