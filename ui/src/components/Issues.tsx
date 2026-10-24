import { Check, Pencil, X } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { Label } from '@/components/Label'
import { Markdown } from '@/components/Markdown'
import { Button } from '@/components/ui/button'
import { ago, inBacklog, inQueue, type Issue } from '@/lib/issues'
import { needsYou, stateOf, type Run } from '@/lib/runs'

type Props = {
  issues: Issue[]
  runs: Run[]
  selected: number | null
  onSelect: (n: number) => void
  onQueue: (n: number) => void
  onUnqueue: (n: number) => void
  onOpenAgents: () => void
  onEdit: (n: number, fields: { title?: string; body?: string }) => Promise<boolean>
  onComment: (n: number, body: string) => Promise<boolean>
}

const comments = (n: number) => (n === 1 ? '1 comment' : `${n} comments`)

export function Issues({ issues, runs, selected, onSelect, onQueue, onUnqueue, onOpenAgents, onEdit, onComment }: Props) {
  const backlog = issues.filter(inBacklog)
  const queue = issues.filter(inQueue)
  const issue = issues.find((i) => i.number === selected) ?? null
  const list = useRef<HTMLOListElement>(null)
  useEffect(() => {
    list.current?.querySelector('[aria-current="true"]')?.scrollIntoView({ block: 'nearest' })
  }, [selected])
  return (
    <div className="flex min-w-0 flex-[999_1_740px] flex-wrap items-stretch">
      {/* 740px is the backlog's 300px basis plus the issue's 440px. Change all three together. */}
      <nav aria-label="Backlog" className="flex min-w-0 max-w-[360px] flex-[1_1_300px] flex-col border-r border-input @min-[740px]:sticky @min-[740px]:top-0 @min-[740px]:h-[100cqh] @min-[740px]:self-start">
        <div className="flex items-baseline justify-between gap-2 px-5 pb-3 pt-5">
          <h2 className="m-0 text-base font-semibold">Backlog</h2>
          <span className="text-xs text-muted-foreground tabular-nums">{backlog.length} open</span>
        </div>
        <ol ref={list} className="m-0 flex-1 list-none overflow-auto overscroll-contain border-t border-input p-0">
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

      <article aria-label="Issue" className="min-w-0 flex-[999_1_440px] overflow-x-clip">
        {issue ? (
          <Reader
            key={issue.number}
            issue={issue}
            run={runs.find((r) => r.number === issue.number) ?? null}
            onEdit={onEdit}
            onComment={onComment}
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
    </div>
  )
}

type ReaderProps = {
  issue: Issue
  run: Run | null
  queuePosition: number
  queueLength: number
  onQueue: (n: number) => void
  onUnqueue: (n: number) => void
  onOpenAgents: () => void
  onEdit: Props['onEdit']
  onComment: Props['onComment']
}

function Reader({ issue, run, queuePosition, queueLength, onQueue, onUnqueue, onOpenAgents, onEdit, onComment }: ReaderProps) {
  const [editing, setEditing] = useState<'title' | 'body' | null>(null)
  const [draft, setDraft] = useState('')
  const [comment, setComment] = useState('')
  const start = (field: 'title' | 'body') => {
    setEditing(field)
    setDraft(field === 'title' ? issue.title : issue.body)
  }
  const save = () => {
    if (!editing) return
    if (!draft.trim() || draft === issue[editing]) return setEditing(null)
    onEdit(issue.number, { [editing]: draft }).then((ok) => ok && setEditing(null))
  }
  const post = () => {
    const text = comment
    setComment('')
    onComment(issue.number, text).then((ok) => ok || setComment(text))
  }
  const keys = (e: React.KeyboardEvent, enterAlone: boolean) => {
    if (e.nativeEvent.isComposing) return
    if (e.key === 'Escape') setEditing(null)
    if (e.key === 'Enter' && (enterAlone || e.metaKey || e.ctrlKey)) {
      e.preventDefault()
      save()
    }
  }
  const saveCancel = (
    <>
      <Button size="icon-lg" onClick={save} aria-label="Save" title={editing === 'title' ? 'Save (Enter)' : 'Save (Ctrl Enter)'}>
        <Check strokeWidth={2} />
      </Button>
      <Button variant="outline" size="icon-lg" onClick={() => setEditing(null)} aria-label="Cancel" title="Cancel (Esc)" className="border-input bg-transparent">
        <X strokeWidth={2} />
      </Button>
    </>
  )
  const queued = queuePosition >= 0
  const merged = issue.phase === 'merged'
  const signal = run ? needsYou(run) : false
  const where = issue.live ? 'running' : queued ? 'queued' : merged ? 'merged' : 'in backlog'
  const runText = run ? (run.step === 'failed' ? 'Failed' : run.driven || run.stop ? `Running · ${stateOf(run)}` : 'Stopped') : 'Running'
  return (
    <div className="flex max-w-[760px] flex-col gap-6 px-10 pb-16 pt-7">
      <div className="flex flex-col gap-2">
        <span className="text-[13px] text-muted-foreground">
          <span className="font-mono text-xs">#{issue.number}</span> · opened {ago(issue.createdAt)} ago by {issue.author.login} · {where}
        </span>
        {editing === 'title' ? (
          <div className="flex items-center gap-2">
            <label htmlFor="f-title" className="sr-only">
              Issue title
            </label>
            <input
              id="f-title"
              autoFocus
              value={draft}
              onChange={(e) => setDraft(e.target.value)}
              onKeyDown={(e) => keys(e, true)}
              className="-ml-[11px] box-border min-w-0 flex-1 rounded-md border border-ring bg-popover px-2 py-1 text-2xl font-semibold leading-[1.3] tracking-[-0.02em] outline-none"
            />
            {saveCancel}
          </div>
        ) : (
          <div className="group flex items-start gap-2">
            <h1 onClick={() => start('title')} className="m-0 flex-1 cursor-text text-2xl font-semibold leading-[1.15] tracking-[-0.02em]">
              {issue.title}
            </h1>
            <Button variant="ghost" size="icon" onClick={() => start('title')} aria-label="Edit title" className="t-micro text-muted-foreground opacity-0 transition-opacity focus-visible:opacity-100 group-hover:opacity-100">
              <Pencil strokeWidth={2} />
            </Button>
          </div>
        )}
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
              <span aria-hidden="true" className={`size-2 rounded-full ${signal ? 'bg-signal' : 'bg-foreground'}`} />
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

      {editing === 'body' ? (
        <div className="flex items-start gap-2">
          <label htmlFor="f-body" className="sr-only">
            Description, Markdown
          </label>
          <textarea
            id="f-body"
            autoFocus
            rows={12}
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
            onKeyDown={(e) => keys(e, false)}
            className="-ml-[11px] box-border min-w-0 flex-1 resize-y rounded-md border border-ring bg-popover p-2.5 font-mono text-[13px] leading-[1.6] outline-none"
          />
          {saveCancel}
        </div>
      ) : (
        <div className="group relative">
          <Button variant="ghost" size="icon" onClick={() => start('body')} aria-label="Edit description" className="t-micro absolute -right-10 -top-1 text-muted-foreground opacity-0 transition-opacity focus-visible:opacity-100 group-hover:opacity-100">
            <Pencil strokeWidth={2} />
          </Button>
          <Markdown text={issue.body} className="text-sm leading-[1.6]" />
        </div>
      )}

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
        <div className="grid grid-cols-[32px_minmax(0,1fr)] gap-3">
          <span aria-hidden="true" className="flex size-8 items-center justify-center rounded-full bg-muted text-xs font-semibold">
            Y
          </span>
          <div className="flex flex-col gap-2">
            <label htmlFor="f-comment" className="sr-only">
              Add a comment
            </label>
            <textarea
              id="f-comment"
              rows={3}
              value={comment}
              onChange={(e) => setComment(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && (e.metaKey || e.ctrlKey) && comment.trim()) post()
              }}
              placeholder="Add a comment"
              className="box-border min-h-[72px] w-full resize-y rounded-md border border-input bg-popover px-4 py-3 text-sm leading-[1.5]"
            />
            <div className="flex justify-end">
              <Button disabled={!comment.trim()} onClick={post} className="text-[13px]">
                Comment
              </Button>
            </div>
          </div>
        </div>
      </section>
    </div>
  )
}
