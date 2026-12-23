import type { Message } from '@/features/chat/data'
import { InlineCode } from '@/features/chat/InlineCode'
import { Thinking } from '@/features/chat/Thinking'

export function MessageLog({ log, thinking }: { log: Message[]; thinking: boolean }) {
  return (
    <div className="mx-auto flex max-w-[720px] flex-col gap-5 px-5 py-6 text-[15px] leading-[1.6]">
      {log.map(([author, text], index) =>
        author === 'you' ? (
          <div key={index} className="max-w-[85%] self-end rounded-2xl bg-user-bubble px-4 py-2.5">
            {text}
          </div>
        ) : (
          <p key={index} className="m-0">
            {text
              .split('`')
              .map((part, position) =>
                position % 2 ? <InlineCode key={position}>{part}</InlineCode> : part,
              )}
          </p>
        ),
      )}
      {thinking && <Thinking />}
    </div>
  )
}
