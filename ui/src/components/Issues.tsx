import { ChevronRight } from 'lucide-react'
import { useState } from 'react'
import { Label } from '@/components/Label'
import { Markdown } from '@/components/Markdown'
import { Button } from '@/components/ui/button'
import { ago, inBacklog, inQueue, type Issue } from '@/lib/issues'

type Props = {
  issues: Issue[]
  selected: number | null
  onSelect: (n: number) => void
  onQueue: (n: number) => void
  onUnqueue: (n: number) => void
  onOpenAgents: () => void
}

const comments = (n: number) => (n === 1 ? '1 comment' : `${n} comments`)

export function Issues({ issues, selected, onSelect, onQueue, onUnqueue, onOpenAgents }: Props) {
  const backlog = issues.filter(inBacklog)
  const queue = issues.filter(inQueue)
  const issue = issues.find((i) => i.number === selected) ?? null
  const [queueOpen, setQueueOpen] = useState(true)
  return (
    <div className="flex min-h-full flex-wrap items-stretch">
      <nav aria-label="Backlog" className="flex min-w-0 max-w-[360px] flex-[1_1_300px] flex-col border-r border-input">
        <div className="flex items-baseline justify-between gap-2 px-5 pb-3 pt-5">
          <h2 className="m-0 text-base font-semibold">Backlog</h2>
          <span className="text-xs text-muted-foreground tabular-nums">{backlog.length} open</span>
        </div>
        <ol className="m-0 flex-1 list-none overflow-auto border-t border-input p-0">
          {backlog.map((i) => (
            <li key={i.number} className="border-b border-border">
              <button
                type="button"
                onClick={() => onSelect(i.number)}
                aria-current={i.number === selected}
                className={`t-micro grid w-full grid-cols-[44px_minmax(0,1fr)] gap-2 border-l-[3px] py-4 pl-[13px] pr-4 text-left transition-[background] hover:bg-muted ${
                  i.number === selected ? 'border-foreground bg-popover' : 'border-transparent'
                }`}
              >
                <span className="pt-[3px] font-mono text-xs text-muted-foreground">#{i.number}</span>
                <span className="flex min-w-0 flex-col gap-2">
                  <span className="line-clamp-2 text-sm font-medium leading-[1.35]">{i.title}</span>
                  {i.labels.length > 0 && (
                    <span className="flex flex-wrap gap-1">
                      {i.labels.map((l) => (
                        <Label key={l.name} name={l.name} />
                      ))}
                    </span>
                  )}
                  <span className="text-xs text-muted-foreground">
                    {i.author.login} · {ago(i.createdAt)}
                    {i.comments.length > 0 && ` · ${comments(i.comments.length)}`}
                  </span>
                </span>
              </button>
            </li>
          ))}
        </ol>
        {backlog.length === 0 && <p className="m-0 px-5 py-6 text-muted-foreground">Nothing left in the backlog.</p>}
      </nav>

      <article aria-label="Issue" className="min-w-0 flex-[999_1_440px] overflow-auto">
        {issue ? (
          <Reader
            issue={issue}
            queuePosition={queue.findIndex((q) => q.number === issue.number)}
            queueLength={queue.length}
            onQueue={onQueue}
            onUnqueue={onUnqueue}
            onOpenAgents={onOpenAgents}
          />
        ) : (
          <div className="px-10 py-16 text-muted-foreground">Pick an issue to read it.</div>
        )}
      </article>

      <aside
        aria-label="Running and queue"
        className="box-border flex min-w-0 max-w-[340px] flex-[1_1_280px] flex-col gap-2 border-l border-input bg-muted px-3 py-4"
      >
        <section aria-label="Queue" className="flex flex-col gap-1">
          <button
            type="button"
            aria-expanded={queueOpen}
            onClick={() => setQueueOpen(!queueOpen)}
            className="flex min-h-8 items-center gap-2 text-foreground"
          >
            <ChevronRight size={14} strokeWidth={2} className={`t-ui transition-transform ${queueOpen ? 'rotate-90' : ''}`} aria-hidden="true" />
            <span className="text-base font-semibold">Queue</span>
            <span className="text-[13px] text-muted-foreground tabular-nums">{queue.length}</span>
          </button>
          {queueOpen && (
            <ol className="m-0 flex list-none flex-col p-0">
              {queue.map((q, at) => (
                <li key={q.number} className="grid grid-cols-[20px_minmax(0,1fr)] items-center gap-2 py-1.5 pl-2">
                  <span className="text-[13px] text-muted-foreground tabular-nums">{at + 1}</span>
                  <button type="button" onClick={() => onSelect(q.number)} className="flex min-w-0 flex-col gap-0.5 text-left">
                    <span className={`truncate text-[13px] ${q.number === selected ? 'font-semibold' : ''}`}>{q.title}</span>
                    <span className="text-xs text-muted-foreground">#{q.number}</span>
                  </button>
                </li>
              ))}
              {queue.length === 0 && <p className="m-0 px-2 py-1 text-[13px] text-muted-foreground">Nothing queued.</p>}
            </ol>
          )}
        </section>
      </aside>
    </div>
  )
}

type ReaderProps = {
  issue: Issue
  queuePosition: number
  queueLength: number
  onQueue: (n: number) => void
  onUnqueue: (n: number) => void
  onOpenAgents: () => void
}

function Reader({ issue, queuePosition, queueLength, onQueue, onUnqueue, onOpenAgents }: ReaderProps) {
  const queued = queuePosition >= 0
  const merged = issue.phase === 'merged'
  const needsYou = issue.standing === 'needs_you'
  const where = issue.live ? 'running' : queued ? 'queued' : merged ? 'merged' : 'in backlog'
  const runText = needsYou ? 'Running · needs you' : issue.driven ? `Running · ${issue.phase ?? 'starting'}` : 'Stopped'
  return (
    <div className="flex max-w-[760px] flex-col gap-6 px-10 pb-16 pt-7">
      <div className="flex flex-col gap-2">
        <span className="text-[13px] text-muted-foreground">
          <span className="font-mono text-xs">#{issue.number}</span> · opened {ago(issue.createdAt)} ago by {issue.author.login} · {where}
        </span>
        <h1 className="m-0 text-2xl font-semibold leading-[1.15] tracking-[-0.02em]">{issue.title}</h1>
        {issue.labels.length > 0 && (
          <div className="flex flex-wrap gap-2">
            {issue.labels.map((l) => (
              <Label key={l.name} name={l.name} />
            ))}
          </div>
        )}
      </div>

      <div className="sticky top-0 z-[2] -mt-3 flex flex-wrap items-center gap-2 border-b border-input bg-background py-3">
        {!issue.live && !queued && !merged && (
          <Button size="lg" onClick={() => onQueue(issue.number)} title="Queue (Q)" className="px-4 text-sm">
            Queue
          </Button>
        )}
        {issue.live && (
          <>
            <span className="mr-1 flex items-center gap-2 text-[13px] text-muted-foreground">
              <span aria-hidden="true" className={`size-2 rounded-full ${needsYou ? 'bg-signal' : 'bg-foreground'}`} />
              {runText}
            </span>
            <Button size="lg" onClick={onOpenAgents} className="px-4 text-sm">
              Open in Agents
            </Button>
          </>
        )}
        {merged && !issue.live && (
          <span className="flex items-center gap-2 text-[13px] text-muted-foreground">
            <span aria-hidden="true" className="size-2 rounded-full bg-diff-add-foreground" />
            Merged
          </span>
        )}
        {queued && (
          <>
            <span className="mr-1 text-[13px] text-muted-foreground">
              Queued · {queuePosition === 0 ? 'next to start' : `position ${queuePosition + 1} of ${queueLength}`}
            </span>
            <Button variant="outline" size="lg" onClick={() => onUnqueue(issue.number)} className="border-input bg-transparent px-4 text-[13px]">
              Remove from queue
            </Button>
          </>
        )}
      </div>

      <Markdown text={issue.body} className="text-sm leading-[1.6]" />

      <section aria-label="Comments" className="flex flex-col gap-3 border-t border-input pt-2">
        <h2 className="m-0 text-sm font-semibold">{issue.comments.length === 0 ? 'No comments' : comments(issue.comments.length)}</h2>
        {issue.comments.map((c, at) => (
          <div key={at} className="grid grid-cols-[32px_minmax(0,1fr)] gap-3">
            <span aria-hidden="true" className="flex size-8 items-center justify-center rounded-full bg-muted text-xs font-semibold">
              {c.author.login.slice(0, 1).toUpperCase()}
            </span>
            <div className="flex flex-col gap-1 rounded-md border border-border bg-card px-4 py-3">
              <span className="text-xs text-muted-foreground">
                <strong className="font-semibold text-foreground">{c.author.login}</strong>
                {c.createdAt && ` · ${ago(c.createdAt)} ago`}
              </span>
              <Markdown text={c.body} className="text-sm leading-[1.5]" />
            </div>
          </div>
        ))}
      </section>
    </div>
  )
}
