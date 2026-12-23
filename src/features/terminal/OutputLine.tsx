import { project } from '@/features/terminal/data'

export function Prompt() {
  return (
    <>
      <span className="text-muted-foreground">{project.name}</span> <span className="text-primary">$</span>
    </>
  )
}

export function OutputLine({ line }: { line: string }) {
  if (!line.startsWith('$ '))
    return <div className="min-h-[19px] whitespace-pre text-muted-foreground">{line}</div>
  return (
    <div className="whitespace-pre">
      <Prompt /> {line.slice(2)}
    </div>
  )
}
