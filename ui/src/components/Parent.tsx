import type { Parent, SubIssue } from '@/lib/issues'

export const progress = (p: Parent) => `${p.subIssues.filter((s) => s.state === 'merged').length}/${p.subIssues.length + p.later.length}`

const stage = (s: SubIssue) => ({ merged: 'Merged', running: s.phase ?? 'Running', queued: 'Queue', waiting: 'Waiting' })[s.state]

const segment = (state: SubIssue['state'] | 'later') =>
  ({
    merged: 'bg-foreground',
    running: 'bg-working',
    queued: 'border border-foreground',
    waiting: 'border border-input',
    later: 'border border-dashed border-input',
  })[state]

const row = (s: SubIssue) => (
  <>
    <span className="font-mono text-xs text-muted-foreground">#{s.number}</span>
    <span className="min-w-0 flex-1 truncate">{s.title}</span>
    <span className="flex items-center gap-1 text-xs text-muted-foreground">
      {s.state === 'running' && <span aria-hidden="true" className="size-2 rounded-full bg-working" />}
      {stage(s)}
    </span>
  </>
)

export function ParentReader({ parent, listed, onSelect }: { parent: Parent; listed: Set<number>; onSelect: (n: number) => void }) {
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
              <li key={s.number}>
                {listed.has(s.number) ? (
                  <button
                    type="button"
                    onClick={() => onSelect(s.number)}
                    className="flex w-full items-baseline gap-2 text-left outline-none hover:underline decoration-input underline-offset-[3px] focus-visible:ring-2 focus-visible:ring-ring"
                  >
                    {row(s)}
                  </button>
                ) : (
                  <div className="flex items-baseline gap-2">{row(s)}</div>
                )}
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
