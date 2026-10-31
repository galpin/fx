import { ChevronRight } from 'lucide-react'
import { useState } from 'react'
import type { Issue, Parent, SubIssue } from '@/lib/issues'

const total = (p: Parent) => p.subIssues.length + p.later.length
const merged = (p: Parent) => p.subIssues.filter((s) => s.state === 'merged').length

const stage = (s: SubIssue) => ({ merged: 'Merged', running: s.phase ?? 'Running', queued: 'Queue', waiting: 'Waiting' })[s.state]

function Mark({ state }: { state: SubIssue['state'] }) {
  if (state === 'merged') return <span aria-label="Merged">✓</span>
  if (state === 'running') return <span aria-label="Running" className="text-working">●</span>
  return <span aria-label="Not started">○</span>
}

type BacklogProps = {
  issue: Issue & { parent: Parent }
  open: number[]
  current: number | null
  onSelect: (n: number) => void
}

export function BacklogParent({ issue, open, current, onSelect }: BacklogProps) {
  const [expanded, setExpanded] = useState(true)
  const { parent } = issue
  const row = (n: number) =>
    `t-micro grid w-full gap-2 border-l-[3px] py-2 pr-5 text-left transition-[background] hover:bg-muted ${n === current ? 'border-foreground bg-popover' : 'border-transparent'}`
  return (
    <>
      <div className="flex items-start">
        <button
          type="button"
          aria-expanded={expanded}
          aria-label={expanded ? `Hide sub-issues of #${issue.number}` : `Show sub-issues of #${issue.number}`}
          onClick={() => setExpanded(!expanded)}
          className="flex size-8 shrink-0 items-center justify-center pl-3 pt-3 text-muted-foreground"
        >
          <ChevronRight size={14} strokeWidth={2} aria-hidden="true" className={`t-ui transition-transform ${expanded ? 'rotate-90' : ''}`} />
        </button>
        <button
          type="button"
          onClick={() => onSelect(issue.number)}
          aria-current={issue.number === current}
          className={`${row(issue.number)} grid-cols-[44px_minmax(0,1fr)_auto] py-4 pl-2`}
        >
          <span className="pt-[3px] font-mono text-xs text-muted-foreground">#{issue.number}</span>
          <span className="line-clamp-2 text-sm font-medium leading-[1.35]">{issue.title}</span>
          <span className="pt-[3px] text-xs text-muted-foreground tabular-nums">
            {merged(parent)}/{total(parent)}
          </span>
        </button>
      </div>
      {expanded && (
        <ul className="m-0 list-none p-0 pb-2">
          {parent.subIssues.map((s) => (
            <li key={s.number}>
              <button
                type="button"
                disabled={!open.includes(s.number)}
                onClick={() => onSelect(s.number)}
                aria-current={s.number === current}
                className={`${row(s.number)} grid-cols-[16px_44px_minmax(0,1fr)] pl-12 text-[13px]`}
              >
                <Mark state={s.state} />
                <span className="font-mono text-xs text-muted-foreground">#{s.number}</span>
                <span className="line-clamp-2">{s.title}</span>
              </button>
            </li>
          ))}
          {parent.later.length > 0 && <li className="py-2 pl-12 pr-5 text-xs text-muted-foreground">{parent.later.length} later</li>}
        </ul>
      )}
    </>
  )
}

const segment = (state: SubIssue['state'] | 'later') =>
  ({
    merged: 'bg-foreground',
    running: 'bg-working',
    queued: 'border border-foreground',
    waiting: 'border border-input',
    later: 'border border-dashed border-input',
  })[state]

export function ParentReader({ parent }: { parent: Parent }) {
  const segments = [...parent.subIssues.map((s) => s.state), ...parent.later.map(() => 'later' as const)]
  return (
    <section aria-label="Parent" className="flex flex-col gap-4">
      <div role="img" aria-label={parent.status} className="flex gap-1">
        {segments.map((state, at) => (
          <span key={at} className={`box-border h-2 flex-1 rounded-[2px] ${segment(state)}`} />
        ))}
      </div>
      <p className="m-0 text-[13px] text-muted-foreground">
        {parent.status} · <span className="tabular-nums">${parent.usd.toFixed(2)}</span> so far
      </p>
      {parent.outline.outcome && (
        <Card title="Outcome">
          <p className="m-0 text-sm leading-[1.6]">{parent.outline.outcome}</p>
        </Card>
      )}
      {parent.outline.decided.length > 0 && (
        <Card title="Decided">
          <ul className="m-0 flex list-none flex-col gap-1 p-0 text-sm leading-[1.5]">
            {parent.outline.decided.map((d) => (
              <li key={d}>{d}</li>
            ))}
          </ul>
        </Card>
      )}
      {parent.subIssues.length > 0 && (
        <Card title="Sub-issues">
          <ul className="m-0 flex list-none flex-col gap-1 p-0 text-sm">
            {parent.subIssues.map((s) => (
              <li key={s.number} className="flex items-baseline gap-2">
                <span className="font-mono text-xs text-muted-foreground">#{s.number}</span>
                <span className="min-w-0 flex-1 truncate">{s.title}</span>
                <span className="flex items-center gap-1 text-xs text-muted-foreground">
                  {s.state === 'running' && <span aria-hidden="true" className="size-2 rounded-full bg-working" />}
                  {stage(s)}
                </span>
              </li>
            ))}
          </ul>
        </Card>
      )}
      {parent.later.length > 0 && (
        <Card title="Later">
          <ul className="m-0 flex list-none flex-col gap-1 p-0 text-sm leading-[1.5]">
            {parent.later.map((l) => (
              <li key={l.title}>
                {l.title}
                {l.note && <span className="text-muted-foreground"> — {l.note}</span>}
              </li>
            ))}
          </ul>
        </Card>
      )}
    </section>
  )
}

function Card({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="flex flex-col gap-2 rounded-md border border-border bg-card px-4 py-3">
      <h3 className="m-0 text-xs font-semibold text-muted-foreground">{title}</h3>
      {children}
    </div>
  )
}
