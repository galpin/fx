import { lastChanged, type Draft, type Explore } from '@/lib/explore'

const drafts = (n: number) => `${n} ${n === 1 ? 'draft' : 'drafts'}`

type Row = { key: string; title: string; note: string | null; trail?: string; changed?: boolean; dashed?: boolean; removed?: boolean }

export function Breakdown({ explore, children }: { explore: Explore; children?: React.ReactNode }) {
  const changed = lastChanged(explore.messages)
  const row = (d: Draft, dashed = false): Row => ({ key: d.id, title: d.title, note: d.note, changed: d.id === changed, dashed })
  const filed: Row[] = explore.filed.map((f) => ({ key: f.id, title: f.title, note: null, trail: `${f.id} · ${f.state}${f.edited ? ' · edited' : ''}`, removed: f.removed }))
  const next = [...filed, ...explore.next.map((d) => row(d))]
  const later = explore.later.map((d) => row(d, true))
  return (
    <aside aria-label="Breakdown" className="flex min-h-0 w-[320px] max-w-[40%] shrink-0 flex-col gap-4 overflow-y-auto border-l border-border px-4 py-4">
      <div className="flex items-baseline justify-between">
        <h3 className="m-0 text-sm font-semibold">Breakdown</h3>
        <span className="text-xs text-muted-foreground tabular-nums">{drafts(explore.next.length)}</span>
      </div>
      <Group title="Next" rows={next} from={1} />
      <Group title="Later" rows={later} from={next.length + 1} />
      {children && <div className="sticky bottom-0 mt-auto bg-card pt-2">{children}</div>}
    </aside>
  )
}

function Group({ title, rows, from }: { title: string; rows: Row[]; from: number }) {
  if (rows.length === 0) return null
  return (
    <section aria-label={title} className="flex flex-col gap-2">
      <h4 className="m-0 text-xs font-semibold text-muted-foreground">{title}</h4>
      <ol className="m-0 flex list-none flex-col gap-2 p-0">
        {rows.map((r, at) => (
          <li
            key={r.key}
            aria-current={r.changed || undefined}
            className={`flex gap-2 border-l-2 pl-2 text-sm leading-[1.4] ${r.changed ? 'border-foreground' : r.dashed ? 'border-dashed border-input' : 'border-transparent'}`}
          >
            <span className="w-4 shrink-0 text-xs text-muted-foreground tabular-nums">{from + at}</span>
            <span className="flex min-w-0 flex-1 flex-col">
              <span className={r.removed ? 'line-through' : ''}>{r.title}</span>
              {(r.note || r.trail) && <span className="text-xs text-muted-foreground">{r.note ?? r.trail}</span>}
            </span>
          </li>
        ))}
      </ol>
    </section>
  )
}
