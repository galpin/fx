import type { Summary } from '@/lib/explore'

type Props = {
  sessions: Summary[]
  onOpen: (session: Summary) => void
}

export function Exploring({ sessions, onOpen }: Props) {
  if (sessions.length === 0) return null
  return (
    <section aria-label="Exploring" className="flex flex-col gap-1 border-t border-border pt-2">
      <div className="flex min-h-8 items-center gap-2 px-2">
        <h2 className="m-0 text-[13px] font-semibold">Exploring</h2>
        <span className="text-[13px] text-muted-foreground tabular-nums">{sessions.length}</span>
      </div>
      <ul className="m-0 flex list-none flex-col p-0">
        {sessions.map((s) => (
          <li key={s.key}>
            <button type="button" onClick={() => onOpen(s)} className="t-micro flex w-full flex-col gap-0.5 rounded-sm p-2 text-left transition-[background] hover:bg-muted">
              <span className="flex w-full items-center gap-2">
                {s.number !== null && <span className="font-mono text-xs text-muted-foreground">#{s.number}</span>}
                <span className="truncate text-[13px]">{s.title || 'New exploration'}</span>
              </span>
              <span className="flex items-center gap-2 text-xs text-muted-foreground">
                {s.busy && (
                  <span role="img" aria-label="Working" className="h-[3px] w-6 overflow-hidden rounded-[2px] bg-input">
                    <span className="sweep block h-[3px]" />
                  </span>
                )}
                {s.drafts > 0 && (
                  <span>
                    {s.drafts} {s.drafts === 1 ? 'draft' : 'drafts'}
                  </span>
                )}
                <span className="tabular-nums">${s.usd.toFixed(2)}</span>
              </span>
            </button>
          </li>
        ))}
      </ul>
    </section>
  )
}
