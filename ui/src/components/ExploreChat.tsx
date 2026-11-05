import { useEffect, useRef, useState } from 'react'
import { Markdown } from '@/components/Markdown'
import { Button } from '@/components/ui/button'
import { lines, type Explore, type Line } from '@/lib/explore'

type Props = { explore: Explore; onSend: (text: string) => Promise<boolean> }

export function ExploreChat({ explore, onSend }: Props) {
  const [reply, setReply] = useState('')
  const log = useRef<HTMLDivElement>(null)
  const atBottom = useRef(true)
  const marks = lines(explore.messages)
  useEffect(() => {
    const el = log.current
    if (el && atBottom.current) el.scrollTop = el.scrollHeight
  })
  const send = async () => {
    const text = reply.trim()
    if (!text || explore.busy) return
    atBottom.current = true
    if (await onSend(text)) setReply('')
  }
  return (
    <div className="flex min-h-0 min-w-0 flex-1 flex-col">
      <div
        ref={log}
        role="log"
        aria-label="Chat"
        onScroll={(e) => {
          const el = e.currentTarget
          atBottom.current = el.scrollHeight - el.scrollTop - el.clientHeight < 24
        }}
        className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-[max(16px,calc((100%-680px)/2))] py-4"
      >
        {explore.messages.map((m, at) =>
          m.from === 'factory' ? (
            <p key={at} className="m-0 max-w-[90%] self-start whitespace-pre-wrap text-[13px] leading-[1.5] text-muted-foreground">
              {m.text}
            </p>
          ) : m.from === 'you' ? (
            <p key={at} className="m-0 max-w-[80%] self-end whitespace-pre-wrap rounded-md bg-muted px-3 py-2 text-sm leading-[1.5]">
              {m.text}
            </p>
          ) : (
            <div key={at} className="flex max-w-[90%] flex-col gap-1 self-start">
              <Markdown text={m.text} className="text-sm leading-[1.6]" />
              {marks[at].map((l, i) => (
                <Action key={i} line={l} />
              ))}
              {m.refused?.map((reason) => (
                <p key={reason} className="m-0 text-[13px] text-muted-foreground">
                  {reason}
                </p>
              ))}
            </div>
          ),
        )}
        {explore.busy && (
          <p role="status" className="m-0 flex items-center gap-2 text-[13px] text-muted-foreground">
            <span aria-hidden="true" className="size-2 rounded-full bg-working" />
            {explore.activity ?? 'Working'}
          </p>
        )}
      </div>
      <div className="flex items-end gap-2 border-t border-border px-[max(12px,calc((100%-680px)/2))] py-3">
        <label htmlFor="explore-reply" className="sr-only">
          Reply
        </label>
        <textarea
          id="explore-reply"
          rows={1}
          value={reply}
          disabled={explore.busy}
          placeholder="Reply"
          onChange={(e) => setReply(e.target.value)}
          onKeyDown={(e) => {
            if (e.key !== 'Enter' || e.shiftKey || e.nativeEvent.isComposing) return
            e.preventDefault()
            send()
          }}
          className="box-border min-h-9 max-h-40 min-w-0 flex-1 resize-none rounded-md border border-input bg-transparent px-3 py-1.5 text-sm leading-5 outline-none [field-sizing:content] disabled:opacity-60"
        />
        <Button disabled={explore.busy || !reply.trim()} onClick={send} className="text-[13px]">
          Send
        </Button>
      </div>
    </div>
  )
}

function Action({ line }: { line: Line }) {
  return (
    <p className="m-0 flex gap-2 text-[13px] leading-[1.4]">
      <span aria-hidden="true" className="w-3 shrink-0 text-muted-foreground">
        {line.mark}
      </span>
      <span>
        <span className={line.mark === '−' ? 'line-through' : ''}>{line.title}</span>
        {line.detail && <span className="text-muted-foreground">, {line.detail}</span>}
      </span>
    </p>
  )
}
