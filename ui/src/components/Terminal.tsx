import { useRef, useState } from 'react'
import { api } from '@/lib/api'

type Line = { kind: 'cmd' | 'out' | 'err'; text: string }

export function Terminal({ number, worktree }: { number: number; worktree: string }) {
  const [lines, setLines] = useState<Line[]>([])
  const [draft, setDraft] = useState('')
  const [history, setHistory] = useState<string[]>([])
  const [at, setAt] = useState<number | null>(null)
  const [busy, setBusy] = useState(false)
  const input = useRef<HTMLInputElement>(null)

  const run = async (command: string) => {
    const text = command.trim()
    if (!text) return
    setHistory((h) => [...h, text])
    setAt(null)
    setDraft('')
    if (text === 'clear') {
      setLines([])
      return
    }
    setLines((l) => [...l, { kind: 'cmd', text }])
    setBusy(true)
    try {
      const r = await api<{ out: string; err: string; code: number | null }>(`runs/${number}/exec`, 'POST', { command: text })
      const more: Line[] = []
      if (r.out) more.push({ kind: 'out', text: r.out.replace(/\n$/, '') })
      if (r.err) more.push({ kind: 'err', text: r.err.replace(/\n$/, '') })
      if (r.code !== 0) more.push({ kind: 'err', text: r.code === null ? 'killed by a signal' : `exit ${r.code}` })
      setLines((l) => [...l, ...more])
    } catch (e) {
      setLines((l) => [...l, { kind: 'err', text: (e as Error).message }])
    } finally {
      setBusy(false)
    }
  }
  const onKey = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === 'Enter') {
      e.preventDefault()
      if (!busy) run(draft)
    } else if (e.key === 'ArrowUp' && history.length) {
      e.preventDefault()
      const i = at === null ? history.length - 1 : Math.max(0, at - 1)
      setAt(i)
      setDraft(history[i])
    } else if (e.key === 'ArrowDown' && at !== null) {
      e.preventDefault()
      const i = at + 1
      setAt(i < history.length ? i : null)
      setDraft(i < history.length ? history[i] : '')
    } else if (e.key === 'l' && e.ctrlKey) {
      e.preventDefault()
      setLines([])
    }
  }
  return (
    <div className="flex min-h-0 flex-1 cursor-text flex-col bg-code text-code-foreground" onClick={() => input.current?.focus({ preventScroll: true })}>
      <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-2 border-b border-border py-1.5 pl-4 pr-2 font-mono text-xs text-muted-foreground">
        <span>{worktree}</span>
        <span>{busy ? 'running' : 'ready'}</span>
      </div>
      <div className="flex min-h-0 flex-1 flex-col-reverse overflow-auto px-4 pb-2 pt-3">
        <div role="log" aria-label="Terminal output" className="flex flex-col font-mono text-xs leading-[1.8]">
          {lines.map((line, i) => (
            <div key={i} className={`grid grid-cols-[16px_minmax(0,1fr)] ${line.kind === 'err' ? 'text-diff-del-foreground' : ''} ${line.kind === 'cmd' ? 'font-medium' : ''}`}>
              <span className="text-muted-foreground">{line.kind === 'cmd' ? '❯' : ''}</span>
              <span className="whitespace-pre-wrap break-words">{line.text}</span>
            </div>
          ))}
        </div>
      </div>
      <div className="grid grid-cols-[16px_minmax(0,1fr)] items-center border-t border-border px-4 pb-3 pt-1.5 font-mono text-xs">
        <span aria-hidden="true">❯</span>
        <label htmlFor="terminal-input" className="sr-only">
          Run a command in the worktree
        </label>
        <input
          id="terminal-input"
          ref={input}
          value={draft}
          readOnly={busy}
          onChange={(e) => {
            setAt(null)
            setDraft(e.target.value)
          }}
          onKeyDown={onKey}
          autoComplete="off"
          spellCheck={false}
          placeholder="type a command · try git status"
          className="min-h-8 min-w-0 border-0 bg-transparent p-0 font-[inherit] text-[inherit] text-code-foreground outline-none"
        />
      </div>
    </div>
  )
}
