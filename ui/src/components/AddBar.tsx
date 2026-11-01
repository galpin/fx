import { X } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { Label } from '@/components/Label'
import { Button } from '@/components/ui/button'
import { api } from '@/lib/api'
import { splitIdea } from '@/lib/idea'
import type { Issue } from '@/lib/issues'

export type Added = { id: number; title: string; number: number | null; state: 'triaging' | 'done' | 'failed'; error: string }

type Props = {
  issues: Issue[]
  mode: 'add' | null
  reload: () => Promise<unknown>
  onClose: () => void
  onExplore: (idea: string) => void
}

export function AddBar({ issues, mode, reload, onClose, onExplore }: Props) {
  const [text, setText] = useState('')
  const [added, setAdded] = useState<Added[]>([])
  const next = useRef(0)
  const panel = useRef<HTMLElement>(null)

  useEffect(() => {
    const outside = (e: PointerEvent) => {
      const target = e.target as Element
      if (panel.current?.contains(target) || target.closest('button[aria-label="Add"]')) return
      onClose()
    }
    document.addEventListener('pointerdown', outside)
    return () => document.removeEventListener('pointerdown', outside)
  }, [onClose])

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

  const keys = (e: React.KeyboardEvent) => {
    if (e.nativeEvent.isComposing) return
    if (e.key === 'Escape') {
      e.preventDefault()
      onClose()
    }
    if (e.key !== 'Enter' || !mode) return
    e.preventDefault()
    const idea = splitIdea(text)
    if (!idea) return
    setText('')
    add(idea)
  }

  return (
    <div className="pointer-events-none absolute inset-x-3 top-3 z-30 flex justify-center">
      <section ref={panel} role="dialog" aria-label="Add" className="pointer-events-auto flex max-h-full w-full max-w-[640px] flex-col overflow-hidden rounded-lg border border-input bg-card shadow-[var(--shadow-lg)]">
        <div className="flex items-center gap-2 py-2 pl-4 pr-3">
          {mode && <span className="rounded-full bg-muted px-2 py-0.5 text-xs font-medium">Add</span>}
          <label htmlFor="add-idea" className="sr-only">
            Idea
          </label>
          <input
            id="add-idea"
            autoFocus
            value={text}
            placeholder="What would you like to build?"
            onChange={(e) => setText(e.target.value)}
            onKeyDown={keys}
            className="min-h-10 min-w-0 flex-1 bg-transparent text-base outline-none"
          />
          <Button variant="outline" size="icon" onClick={onClose} aria-label="Close" title="Close (Esc)" className="border-input bg-transparent">
            <X strokeWidth={2} />
          </Button>
        </div>
        {text.trim() && (
          <button
            type="button"
            onClick={() => {
              onExplore(text.trim())
              onClose()
            }}
            className="t-micro border-t border-input px-4 py-3 text-left text-sm transition-[background] hover:bg-muted"
          >
            Explore ‘{text.trim()}’
          </button>
        )}
        <AddedList added={added} issues={issues} />
      </section>
    </div>
  )
}

export function AddedList({ added, issues }: { added: Added[]; issues: Issue[] }) {
  if (added.length === 0) return null
  return (
    <ol className="m-0 max-h-[50vh] list-none overflow-auto border-t border-input p-0">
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
