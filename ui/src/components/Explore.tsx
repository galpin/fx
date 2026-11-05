import { Minus, X } from 'lucide-react'
import { tool } from '@/components/Controls'
import { useCallback, useEffect, useRef, useState } from 'react'
import { createPortal } from 'react-dom'
import { Breakdown } from '@/components/Breakdown'
import { ExploreChat } from '@/components/ExploreChat'
import { Terminal } from '@/components/Terminal'
import { Button } from '@/components/ui/button'
import { api } from '@/lib/api'
import type { Explore as State } from '@/lib/explore'

const TABS = ['Chat', 'Outline', 'Terminal'] as const
type Tab = (typeof TABS)[number]

type Status = { failed: string } | { filed: number[] }

type Props = {
  // `issues/{n}/explore`, or `explore/{key}` until the exploration has a parent.
  route: string
  title?: string
  url?: string
  onSend: (text: string) => Promise<boolean>
  onHide: () => void
  onClose: () => Promise<boolean>
  onParent?: (number: number) => void
}

export function Explore({ route, title, url, onSend, onHide, onClose, onParent }: Props) {
  const [state, setState] = useState<State | null>(null)
  const [sending, setSending] = useState(false)
  const [tab, setTab] = useState<Tab>('Chat')
  const [shellSeen, setShellSeen] = useState(false)
  const [confirming, setConfirming] = useState(false)
  const [ended, setEnded] = useState(false)
  const [status, setStatus] = useState<Status | null>(null)
  const before = useRef<{ filed: Set<number>; messages: number; after: number } | null>(null)
  const issued = useRef(0)
  const loaded = useRef(0)
  const load = useCallback(() => {
    const id = ++issued.current
    return api<State>(route).then(
      (next) => {
        loaded.current = id
        setState(next)
      },
      (e: Error) => {
        if (e.message.endsWith(': 404')) setEnded(true)
      },
    )
  }, [route])
  const number = state?.number ?? null
  useEffect(() => {
    if (number !== null) onParent?.(number)
  }, [number, onParent])
  const busy = state?.busy ?? true
  useEffect(() => {
    if (ended) return
    load()
    const timer = setInterval(load, busy ? 1000 : 5000)
    return () => clearInterval(timer)
  }, [load, busy, ended])

  useEffect(() => {
    if (!state || state.busy || !before.current || loaded.current <= before.current.after) return
    const { filed, messages } = before.current
    before.current = null
    const stopped = state.messages
      .slice(messages)
      .flatMap((m) => (m.from === 'factory' ? (m.text.match(/^Filing stopped: .*$/m) ?? []) : []))[0]
    setStatus(stopped ? { failed: stopped } : { filed: state.filed.map((f) => f.number).filter((n) => !filed.has(n)) })
  }, [state])

  const drafts = state?.next.length ?? 0
  const send = async (text: string) => {
    setSending(true)
    const ok = await onSend(text)
    await load()
    setSending(false)
    return ok
  }
  const file = async () => {
    setSending(true)
    setStatus(null)
    before.current = state && {
      filed: new Set(state.filed.map((f) => f.number)),
      messages: state.messages.length,
      after: Infinity,
    }
    await api(`${route}/file`, 'POST').then(
      () => {
        if (before.current) before.current.after = issued.current
      },
      (e: Error) => {
        before.current = null
        setStatus({ failed: e.message })
      },
    )
    await load()
    setSending(false)
  }
  const discarding = number === null && (state?.messages.some((m) => m.from === 'you') ?? false)
  const close = () => (discarding || drafts > 0 ? setConfirming(true) : onClose())
  return (
    <div
      role="dialog"
      aria-label="Explore"
      onKeyDown={(e) => e.key === 'Escape' && tab !== 'Terminal' && onHide()}
      className="flex h-full w-full flex-col overflow-hidden"
    >
      <div className="flex min-h-10 flex-wrap items-center gap-2 border-b border-border py-1 pl-4 pr-1.5">
        {number !== null && (
          <a
            href={url}
            target="_blank"
            rel="noreferrer"
            title={`Open issue #${number}`}
            className="font-mono text-xs text-muted-foreground underline decoration-input underline-offset-[3px] hover:text-foreground"
          >
            #{number}
          </a>
        )}
        <h2 className="m-0 min-w-0 flex-[0_1_auto] truncate text-sm font-semibold">{title || state?.title || 'New exploration'}</h2>
        <span className="text-[13px] text-muted-foreground">Exploring</span>
        {state && (
          <span className="whitespace-nowrap text-[13px] text-muted-foreground tabular-nums">
            explorer · {state.model} · ${state.usd.toFixed(2)}
          </span>
        )}
        <button type="button" onClick={onHide} aria-label="Hide" title="Hide, keeping the chat" className={`${tool} ml-auto`}>
          <Minus strokeWidth={2} />
        </button>
        <button type="button" onClick={close} aria-label="Close" title="Close and discard" className={tool}>
          <X strokeWidth={2} />
        </button>
      </div>
      <div className="flex min-h-9 items-stretch border-b border-border pl-2 pr-4">
        <div role="tablist" aria-label="Explore views" className="flex items-stretch gap-1">
          {TABS.map((t) => (
            <button
              key={t}
              role="tab"
              type="button"
              aria-selected={tab === t}
              onClick={() => {
                setTab(t)
                if (t === 'Terminal') setShellSeen(true)
              }}
              className={`-mb-px flex min-h-9 items-center border-b-2 px-2.5 text-[13px] ${
                tab === t ? 'border-foreground font-medium text-foreground' : 'border-transparent text-muted-foreground'
              }`}
            >
              {t}
            </button>
          ))}
        </div>
      </div>
      <div role="tabpanel" aria-label={tab} className="flex min-h-0 flex-1 bg-card">
        {ended && (
          <p role="alert" className="m-0 p-4 text-[13px] text-destructive">
            This chat has ended; close it and open Explore again.
          </p>
        )}
        {!ended && tab === 'Chat' &&
          (state ? (
            <>
              <div className="flex min-h-0 min-w-0 flex-1 flex-col">
                <ExploreChat explore={{ ...state, busy: state.busy || sending }} onSend={send} />
                {status && <FilingStatus status={status} url={url} />}
              </div>
              <Breakdown explore={state}>
                <Button disabled={busy || sending} onClick={file} className="w-full text-[13px]">
                  File and triage {drafts} {drafts === 1 ? 'issue' : 'issues'}
                </Button>
              </Breakdown>
            </>
          ) : (
            <p className="m-0 p-4 text-[13px] text-muted-foreground">Loading…</p>
          ))}
        {!ended && tab === 'Outline' && state && <Outline outline={state.outline} />}
        {shellSeen && (
          <div className={tab === 'Terminal' ? 'contents' : 'hidden'}>
            <Terminal route="shell" />
          </div>
        )}
      </div>
      {confirming &&
        createPortal(
          <div
            onClick={() => setConfirming(false)}
            onKeyDown={(e) => e.key === 'Escape' && setConfirming(false)}
            className="fixed inset-0 z-50 flex items-center justify-center bg-[var(--scrim)]"
          >
            <section
              role="dialog"
              aria-modal="true"
              aria-labelledby="explore-close-title"
              onClick={(e) => e.stopPropagation()}
              className="flex w-full max-w-sm flex-col gap-4 rounded-lg border border-input bg-card p-5 shadow-[var(--shadow-lg)]"
            >
              {discarding ? (
                <div className="flex flex-col gap-1">
                  <h2 id="explore-close-title" className="text-sm font-semibold">
                    Discard this exploration?
                  </h2>
                  <p className="text-[13px] text-muted-foreground">Nothing is on GitHub yet, so the chat and its breakdown are lost.</p>
                </div>
              ) : (
                <h2 id="explore-close-title" className="text-sm font-semibold">
                  Close the chat? {drafts} {drafts === 1 ? "draft isn't" : "drafts aren't"} filed and will be lost.
                </h2>
              )}
              <div className="flex justify-end gap-2">
                <Button autoFocus variant="outline" onClick={() => setConfirming(false)} className="border-input bg-transparent text-[13px]">
                  Keep chatting
                </Button>
                <Button onClick={() => onClose().then((ok) => ok || setConfirming(false))} className="text-[13px]">
                  {discarding ? 'Discard' : 'Close'}
                </Button>
              </div>
            </section>
          </div>,
          document.body,
        )}
    </div>
  )
}

function FilingStatus({ status, url }: { status: Status; url?: string }) {
  if ('failed' in status) {
    return (
      <p role="alert" className="m-0 border-t border-border px-4 py-3 text-[13px] text-destructive">
        {status.failed}
      </p>
    )
  }
  const { filed } = status
  return (
    <div role="status" className="flex flex-col gap-1 border-t border-border px-4 py-3 text-[13px]">
      <p className="m-0 font-medium">
        {filed.length === 0 ? 'Filed changes' : `Filed ${filed.length} ${filed.length === 1 ? 'issue' : 'issues'}`}
        {filed.map((n) => (
          <span key={n}>
            {' '}
            {url ? (
              <a
                href={url.replace(/\d+$/, String(n))}
                target="_blank"
                rel="noreferrer"
                className="font-mono text-xs font-normal text-muted-foreground underline decoration-input underline-offset-[3px] hover:text-foreground"
              >
                #{n}
              </a>
            ) : (
              <span className="font-mono text-xs font-normal text-muted-foreground">#{n}</span>
            )}
          </span>
        ))}
      </p>
      <p className="m-0 text-muted-foreground">You can carry on with the chat or close it.</p>
    </div>
  )
}

function Outline({ outline }: { outline: State['outline'] }) {
  return (
    <div className="flex min-w-0 flex-1 flex-col gap-4 overflow-auto p-4">
      {outline.outcome ? (
        <section className="flex flex-col gap-1">
          <h3 className="m-0 text-xs font-semibold text-muted-foreground">Outcome</h3>
          <p className="m-0 text-sm leading-[1.6]">{outline.outcome}</p>
        </section>
      ) : (
        <p className="m-0 text-[13px] text-muted-foreground">No outline yet.</p>
      )}
      {outline.decided.length > 0 && (
        <section className="flex flex-col gap-1">
          <h3 className="m-0 text-xs font-semibold text-muted-foreground">Decided</h3>
          <ul className="m-0 flex list-none flex-col gap-1 p-0 text-sm leading-[1.5]">
            {outline.decided.map((d) => (
              <li key={d}>{d}</li>
            ))}
          </ul>
        </section>
      )}
    </div>
  )
}
