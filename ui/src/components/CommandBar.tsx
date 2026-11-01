import { Plus } from 'lucide-react'
import { useRef, useState } from 'react'
import { Scrim } from '@/components/Controls'
import { Label } from '@/components/Label'
import { api } from '@/lib/api'
import { splitIdea } from '@/lib/idea'
import type { Issue } from '@/lib/issues'

export type Added = { id: number; title: string; number: number | null; state: 'triaging' | 'done' | 'failed'; error: string }

const kbd = 'flex h-5 items-center rounded-sm bg-muted px-1.5 font-mono text-xs font-medium'

type Props = {
  open: boolean
  onOpen: () => void
  onClose: () => void
  issues: Issue[]
  reload: () => Promise<unknown>
  onExplore: (idea: string) => void
}

export function CommandBar({ open, onOpen, ...bar }: Props) {
  if (open) return <Bar {...bar} />
  return (
    <button
      type="button"
      onClick={onOpen}
      aria-haspopup="dialog"
      aria-keyshortcuts="Meta+K N"
      aria-label="Add an idea"
      title="Add an idea (⌘K)"
      className="t-micro absolute left-1/2 top-4 z-30 box-border flex h-8 w-[400px] -translate-x-1/2 items-center gap-2 rounded-md border border-input bg-card pl-3 pr-1.5 text-left text-muted-foreground shadow-[var(--shadow-sm)] transition-[color] hover:text-foreground max-[900px]:w-8 max-[900px]:justify-center max-[900px]:p-0"
    >
      <Plus size={14} strokeWidth={2} aria-hidden="true" className="shrink-0" />
      <span className="flex-1 max-[900px]:hidden">Add an idea</span>
      <kbd className={`${kbd} max-[900px]:hidden`}>⌘K</kbd>
    </button>
  )
}

function Bar({ issues, reload, onClose, onExplore }: Omit<Props, 'open' | 'onOpen'>) {
  const [text, setText] = useState('')
  const [added, setAdded] = useState<Added[]>([])
  const next = useRef(0)
  const idea = text.trim()

  const patch = (id: number, over: Partial<Added>) => setAdded((rows) => rows.map((r) => (r.id === id ? { ...r, ...over } : r)))

  const add = async (idea: { title: string; body: string }) => {
    const id = next.current++
    setAdded((rows) => [{ id, title: idea.title, number: null, state: 'triaging', error: '' }, ...rows])
    try {
      const { number } = await api<{ number: number }>('issues', 'POST', idea)
      patch(id, { number })
      reload()
      await api(`issues/${number}/triage`, 'POST')
      await reload()
      patch(id, { state: 'done' })
    } catch (e) {
      await reload()
      patch(id, { state: 'failed', error: (e as Error).message })
    }
  }

  const submit = () => {
    const idea = splitIdea(text)
    if (!idea) return
    setText('')
    add(idea)
  }

  const keys = (e: React.KeyboardEvent) => {
    if (e.nativeEvent.isComposing) return
    if (e.key === 'Escape') {
      e.preventDefault()
      onClose()
    }
    if (e.key !== 'Enter') return
    e.preventDefault()
    submit()
  }

  const row = 't-micro flex h-8 w-full items-center gap-2.5 rounded-sm px-2 text-left text-[13px] transition-[background]'
  return (
    <>
      <Scrim onClose={onClose} />
      <section
        role="dialog"
        aria-label="Command bar"
        className="absolute left-1/2 top-4 z-50 box-border flex max-h-[calc(100%-32px)] w-[min(560px,calc(100%-32px))] -translate-x-1/2 flex-col gap-0.5 overflow-hidden rounded-lg border border-input bg-card p-1.5 shadow-[var(--shadow-lg)]"
      >
        <div className="mb-1 flex h-8 shrink-0 items-center gap-2 border-b border-border pl-2 pr-1.5">
          <Plus size={14} strokeWidth={2} aria-hidden="true" className="shrink-0" />
          <label htmlFor="add-idea" className="sr-only">
            Idea
          </label>
          <input
            id="add-idea"
            autoFocus
            value={text}
            placeholder="Add an idea"
            onChange={(e) => setText(e.target.value)}
            onKeyDown={keys}
            className="min-w-0 flex-1 bg-transparent text-sm outline-none"
          />
          <kbd className={kbd}>esc</kbd>
        </div>
        {idea && (
          <>
            <button type="button" onClick={submit} className={`${row} bg-muted shadow-[inset_0_0_0_1px_var(--input)]`}>
              <span className="min-w-0 flex-1 truncate">Add ‘{idea}’</span>
              <kbd className="font-mono text-xs font-medium text-muted-foreground">↵</kbd>
            </button>
            <button
              type="button"
              onClick={() => {
                onExplore(idea)
                onClose()
              }}
              className={`${row} hover:bg-muted`}
            >
              <span className="min-w-0 flex-1 truncate">Explore ‘{idea}’</span>
            </button>
          </>
        )}
        <AddedList added={added} issues={issues} />
      </section>
    </>
  )
}

export function AddedList({ added, issues }: { added: Added[]; issues: Issue[] }) {
  if (added.length === 0) return null
  return (
    <ol className="-mx-1.5 -mb-1.5 mt-1 min-h-0 list-none overflow-auto border-t border-border p-0">
      {added.map((row) => (
        <Row key={row.id} row={row} issue={issues.find((i) => i.number === row.number)} />
      ))}
    </ol>
  )
}

function Row({ row, issue }: { row: Added; issue: Issue | undefined }) {
  const triaged = row.state === 'done' && issue
  return (
    <li className="grid grid-cols-[44px_minmax(0,1fr)] gap-2 border-b border-border px-4 py-3 last:border-b-0">
      <span className="pt-[3px] font-mono text-xs text-muted-foreground">{row.number ? `#${row.number}` : ''}</span>
      <span className="flex min-w-0 flex-col gap-1">
        <span className="line-clamp-2 text-sm font-medium leading-[1.35]">{triaged ? issue.title : row.title}</span>
        {row.state === 'triaging' && <span className="text-xs text-muted-foreground">Triaging…</span>}
        {row.state === 'failed' && (
          <span role="alert" className="text-xs text-muted-foreground">
            {row.error}
          </span>
        )}
        {triaged && (
          <span className="flex flex-wrap gap-1">
            {issue.labels.map((l) => (
              <Label key={l.name} name={l.name} />
            ))}
          </span>
        )}
      </span>
    </li>
  )
}
