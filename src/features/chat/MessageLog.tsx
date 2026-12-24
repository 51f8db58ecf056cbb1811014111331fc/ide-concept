import { AgentRow } from '@/features/chat/AgentRow'
import type { Message } from '@/features/chat/data'
import { InlineCode } from '@/features/chat/InlineCode'
import { WorkingTime } from '@/features/chat/WorkingTime'

const PENDING_REPLY: Message = ['agent', '']

interface MessageLogProps {
  log: Message[]
  running: boolean
  thinking: boolean
}

export function MessageLog({ log, running, thinking }: MessageLogProps) {
  const messages = thinking ? [...log, PENDING_REPLY] : log
  return (
    <div className="mx-auto flex max-w-[720px] flex-col gap-5 px-5 py-6 text-[15px] leading-[1.6]">
      {messages.map(([author, text], index) =>
        author === 'you' ? (
          <div key={index} className="max-w-[85%] self-end rounded-2xl bg-user-bubble px-4 py-2.5">
            {text}
          </div>
        ) : (
          <AgentRow key={index} working={running && index === messages.length - 1}>
            {text ? <AgentText text={text} /> : <WorkingTime />}
          </AgentRow>
        ),
      )}
    </div>
  )
}

function AgentText({ text }: { text: string }) {
  return (
    <p className="m-0">
      {text
        .split('`')
        .map((part, position) => (position % 2 ? <InlineCode key={position}>{part}</InlineCode> : part))}
    </p>
  )
}
