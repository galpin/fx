import { ChevronRight, Minus, Plus } from 'lucide-react'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { Exploring } from '@/components/Exploring'
import { ReviewNeeded } from '@/components/ReviewNeeded'
import { Label } from '@/components/Label'
import type { Summary } from '@/lib/explore'
import type { Issue } from '@/lib/issues'
import { dot, LANES, stateOf, working as isWorking, type Run } from '@/lib/runs'

type Props = {
  runs: Run[]
  queue: Issue[]
  titles: Map<number, string>
  partOf: Map<number, number>
  limit: number
  running: number
  selected: number | null
  queueOpen: boolean
  sessions: Summary[]
  onOpenSession: (session: Summary) => void
  onSelect: (n: number) => void
  onLimit: (n: number) => void
  onResume: (n: number) => void
}

export function Running({ runs, queue, titles, partOf, limit, running, selected, queueOpen: open, sessions, onOpenSession, onSelect, onLimit, onResume }: Props) {
  const [queueOpen, setQueueOpen] = useState(open)
  return (
    <>
      <section aria-label="Running" className="flex flex-col gap-2">
        <div className="flex min-h-8 items-center gap-2 px-2">
          <h2 className="m-0 text-[13px] font-semibold">Running</h2>
          <span className="text-[13px] text-muted-foreground tabular-nums">
            {running} of {limit}
          </span>
          <span className="flex-1" />
          <div role="group" aria-label="Agent limit" title="How many agents run at once" className="flex items-center rounded-md border border-input bg-background">
            <Button variant="ghost" size="icon" aria-label="Fewer agents" onClick={() => onLimit(limit - 1)} className="size-[30px] rounded-sm">
              <Minus strokeWidth={2} />
            </Button>
            <span className="min-w-[18px] text-center text-[13px] tabular-nums">{limit}</span>
            <Button variant="ghost" size="icon" aria-label="More agents" onClick={() => onLimit(limit + 1)} className="size-[30px] rounded-sm">
              <Plus strokeWidth={2} />
            </Button>
          </div>
        </div>
        <ul className="m-0 flex list-none flex-col p-0">
          {runs.map((r) => {
            const lane = r.lane ? LANES.indexOf(r.lane) : -1
            const working = isWorking(r)
            return (
              <li key={r.number}>
                <button
                  type="button"
                  onClick={() => onSelect(r.number)}
                  aria-current={r.number === selected}
                  className={`t-micro flex w-full flex-col gap-2 rounded-sm p-2 text-left transition-[background] hover:bg-muted ${
                    r.number === selected ? 'bg-popover' : ''
                  }`}
                >
                  <span className="grid w-full grid-cols-[8px_auto_minmax(0,1fr)] items-center gap-2">
                    <span aria-hidden="true" className={`size-2 rounded-full ${dot(r)}`} />
                    <span className="font-mono text-xs text-muted-foreground">#{r.number}</span>
                    <span className="truncate text-[13px]">{titles.get(r.number) ?? r.branch}</span>
                    {r.yolo && (
                      <span className="col-start-3">
                        <Label name="yolo" />
                      </span>
                    )}
                    <PartOf parent={partOf.get(r.number)} className="col-start-3" />
                  </span>
                  <span className="grid w-full grid-cols-[repeat(5,minmax(0,1fr))_108px] items-center gap-1">
                    {LANES.map((l, i) => (
                      <span key={l} className="h-[3px] overflow-hidden rounded-[2px] bg-input">
                        <span
                          className={`block h-[3px] ${working && i === lane ? 'sweep' : 'bg-foreground'}`}
                          style={{ width: i < lane || (working && i === lane) ? '100%' : i === lane ? '50%' : '0' }}
                        />
                      </span>
                    ))}
                    <span className="whitespace-nowrap text-right text-xs text-muted-foreground">{stateOf(r)}</span>
                  </span>
                  <ReviewNeeded decision={r.decision} compact />
                </button>
                {!r.driven && !r.stop && r.step !== 'failed' && (
                  <div className="flex justify-end px-2 pb-2">
                    <Button variant="outline" size="sm" onClick={() => onResume(r.number)} className="h-8 border-input bg-transparent text-xs">
                      Resume
                    </Button>
                  </div>
                )}
              </li>
            )
          })}
        </ul>
        {runs.length === 0 && <p className="m-0 px-2 py-1 text-[13px] text-muted-foreground">Nothing running.</p>}
      </section>

      <section aria-label="Queue" className="flex flex-col gap-1 border-t border-border pt-2">
        <button type="button" aria-expanded={queueOpen} onClick={() => setQueueOpen(!queueOpen)} className="flex min-h-8 items-center gap-2 px-2 text-foreground">
          <ChevronRight size={14} strokeWidth={2} className={`t-ui transition-transform ${queueOpen ? 'rotate-90' : ''}`} aria-hidden="true" />
          <span className="text-[13px] font-semibold">Queue</span>
          <span className="text-[13px] text-muted-foreground tabular-nums">{queue.length}</span>
        </button>
        {queueOpen && (
          <ol className="m-0 flex list-none flex-col p-0">
            {queue.map((q, at) => (
              <li key={q.number} className="grid grid-cols-[20px_minmax(0,1fr)] items-center gap-2 py-1.5 pl-2">
                <span className="text-[13px] text-muted-foreground tabular-nums">{at + 1}</span>
                <button type="button" onClick={() => onSelect(q.number)} className="flex min-w-0 flex-col gap-0.5 text-left">
                  <span className={`truncate text-[13px] ${q.number === selected ? 'font-semibold' : ''}`}>{q.title}</span>
                  <span className="text-xs text-muted-foreground">
                    #{q.number}
                    <PartOf parent={partOf.get(q.number)} />
                  </span>
                </button>
              </li>
            ))}
            {queue.length === 0 && <p className="m-0 px-2 py-1 text-[13px] text-muted-foreground">Nothing queued.</p>}
          </ol>
        )}
      </section>

      <Exploring sessions={sessions} onOpen={onOpenSession} />
    </>
  )
}

function PartOf({ parent, className = '' }: { parent: number | undefined; className?: string }) {
  if (parent === undefined) return null
  return <span className={`text-xs text-muted-foreground ${className}`}> part of #{parent}</span>
}
