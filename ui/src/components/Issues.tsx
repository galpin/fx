import { Check, MessagesSquare, Pencil, Plus, X } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { createPortal } from 'react-dom'
import { ReviewNeeded } from '@/components/ReviewNeeded'
import { Label } from '@/components/Label'
import { ParentReader, progress } from '@/components/Parent'
import { Markdown } from '@/components/Markdown'
import { Questions } from '@/components/Questions'
import { Button } from '@/components/ui/button'
import { ago, inQueue, type Issue } from '@/lib/issues'
import { dot, needsYou, stateOf, type Run } from '@/lib/runs'

type Props = {
  issues: Issue[]
  runs: Run[]
  selected: number | null
  onSelect: (n: number) => void
  onQueue: (n: number) => void
  onYolo: (n: number) => void
  onUnqueue: (n: number) => void
  triaging: number[]
  onTriage: (n: number) => void
  onOpenAgents: () => void
  onExplore: (n: number) => void
  onBegin: () => void
  onEdit: (n: number, fields: { title?: string; body?: string }) => Promise<boolean>
  onComment: (n: number, body: string) => Promise<boolean>
  onAnswer: (n: number, answers: string[], questions: string[]) => Promise<boolean>
  onRemove: (n: number) => Promise<boolean>
  onCreate: (fields: { title: string; body: string }) => Promise<boolean>
  composing: boolean
  onCompose: (composing: boolean) => void
  exploring?: boolean
}

const comments = (n: number) => (n === 1 ? '1 comment' : `${n} comments`)

export function Issues({ issues, runs, selected, onSelect, onQueue, onYolo, onUnqueue, triaging, onTriage, onOpenAgents, onExplore, onBegin, onEdit, onComment, onAnswer, onRemove, onCreate, composing, onCompose, exploring }: Props) {
  const queue = issues.filter(inQueue)
  const current = composing ? null : selected
  const issue = issues.find((i) => i.number === current) ?? null
  const list = useRef<HTMLOListElement>(null)
  useEffect(() => {
    list.current?.querySelector('[aria-current="true"]')?.scrollIntoView({ block: 'nearest' })
  }, [current])
  return (
    <div className="flex min-w-0 flex-[999_1_740px] flex-wrap items-stretch">
      {/* 740px is the backlog's 300px basis plus the issue's 440px. Change all three together. */}
      <nav aria-label="Backlog" className="flex min-w-0 max-w-[360px] flex-[1_1_300px] flex-col border-r border-input @min-[740px]:sticky @min-[740px]:top-0 @min-[740px]:h-[100cqh] @min-[740px]:self-start">
        <div className="flex flex-col gap-3 px-4 pb-3 pt-16">
          <div className="flex items-baseline gap-2">
            <h2 className="m-0 text-[13px] font-semibold">Backlog</h2>
            <span className="text-xs text-muted-foreground tabular-nums">{issues.length} open</span>
          </div>
          <div className="flex gap-2">
            <Button variant="outline" onClick={() => onCompose(true)} className="flex-1 border-input bg-transparent text-[13px]">
              <Plus strokeWidth={2} />
              New issue
            </Button>
            <Button variant="outline" onClick={onBegin} className="flex-1 border-input bg-transparent text-[13px]">
              <MessagesSquare strokeWidth={2} />
              Explore
            </Button>
          </div>
        </div>
        {issues.length === 0 && <p className="m-0 border-t border-input px-4 py-3 text-[13px] text-muted-foreground">Nothing in the backlog.</p>}
        <ol ref={list} className="m-0 flex-1 list-none empty:hidden overflow-auto overscroll-contain border-t border-input p-0">
          {issues.map((i) => (
            <li key={i.number} className="border-b border-border">
              <button
                type="button"
                onClick={() => {
                  onCompose(false)
                  onSelect(i.number)
                }}
                aria-current={i.number === current}
                className={`t-micro grid w-full grid-cols-[44px_minmax(0,1fr)] gap-2 border-l-[3px] py-3 pl-[13px] pr-4 text-left transition-[background] hover:bg-muted ${
                  i.number === current ? 'border-foreground bg-popover' : 'border-transparent'
                }`}
              >
                <span className="pt-[3px] font-mono text-xs text-muted-foreground">#{i.number}</span>
                <span className="flex min-w-0 flex-col gap-2">
                  <span className="line-clamp-2 text-sm font-medium leading-[1.35]">{i.title}</span>
                  {(i.labels.length > 0 || i.yolo) && (
                    <span className="flex flex-wrap gap-1">
                      {i.yolo && <Label name="yolo" />}
                      {i.labels.map((l) => (
                        <Label key={l.name} name={l.name} />
                      ))}
                    </span>
                  )}
                  <span className="text-xs text-muted-foreground">
                    {i.author.login} · {ago(i.createdAt)}
                    {i.comments.length > 0 && ` · ${comments(i.comments.length)}`}
                    {i.parent && ` · ${progress(i.parent)}`}
                    {i.partOf !== undefined && ` · part of #${i.partOf}`}
                    {queue.includes(i) && ` · queued ${queue.indexOf(i) + 1}`}
                    {i.live && <Stage run={runs.find((r) => r.number === i.number)} />}
                  </span>
                </span>
              </button>
            </li>
          ))}
        </ol>
      </nav>

      <article aria-label="Issue" className={`min-w-0 flex-[999_1_440px] overflow-x-clip ${exploring ? 'invisible' : ''}`}>
        {composing ? (
          <Composer
            onCancel={() => onCompose(false)}
            onCreate={(fields) => onCreate(fields).then((ok) => ok && onCompose(false))}
          />
        ) : issue ? (
          <Reader
            key={issue.number}
            issue={issue}
            run={runs.find((r) => r.number === issue.number) ?? null}
            listed={new Set(issues.map((i) => i.number))}
            onSelect={onSelect}
            onEdit={onEdit}
            onComment={onComment}
            onAnswer={onAnswer}
            onRemove={onRemove}
            queuePosition={queue.findIndex((q) => q.number === issue.number)}
            queueLength={queue.length}
            onQueue={onQueue}
            onYolo={onYolo}
            onUnqueue={onUnqueue}
            triaging={triaging.includes(issue.number)}
            onTriage={onTriage}
            onOpenAgents={onOpenAgents}
            onExplore={onExplore}
          />
        ) : (
          issues.length > 0 && <div className="flex h-full items-center justify-center text-[13px] text-muted-foreground">Pick an issue to read it.</div>
        )}
      </article>
    </div>
  )
}

function Stage({ run }: { run: Run | undefined }) {
  if (!run) return null
  return (
    <>
      {' · '}
      <span className="inline-flex items-center gap-1.5">
        <span aria-hidden="true" className={`size-2 rounded-full ${dot(run)}`} />
        {needsYou(run) ? 'needs you' : stateOf(run)}
      </span>
    </>
  )
}

function Composer({ onCancel, onCreate }: { onCancel: () => void; onCreate: (fields: { title: string; body: string }) => Promise<unknown> }) {
  const [title, setTitle] = useState('')
  const [body, setBody] = useState('')
  const [busy, setBusy] = useState(false)
  const ready = title.trim() !== '' && !busy
  const create = () => {
    if (!ready) return
    setBusy(true)
    onCreate({ title, body }).finally(() => setBusy(false))
  }
  const keys = (e: React.KeyboardEvent) => {
    if (e.nativeEvent.isComposing) return
    if (e.key === 'Escape') onCancel()
    if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
      e.preventDefault()
      create()
    }
  }
  return (
    <div className="mx-auto flex max-w-[760px] flex-col gap-4 px-6 pb-16 pt-4">
      <h1 className="m-0 text-xl font-semibold leading-[1.15] tracking-[-0.02em]">New issue</h1>
      <label htmlFor="n-title" className="sr-only">
        Issue title
      </label>
      <input
        id="n-title"
        autoFocus
        value={title}
        placeholder="Title"
        onChange={(e) => setTitle(e.target.value)}
        onKeyDown={keys}
        className="box-border w-full rounded-md border border-input bg-popover px-3 py-2 text-xl font-semibold leading-[1.3] tracking-[-0.02em] outline-none focus-visible:border-ring"
      />
      <label htmlFor="n-body" className="sr-only">
        Description, Markdown
      </label>
      <textarea
        id="n-body"
        value={body}
        placeholder="Description, Markdown"
        onChange={(e) => setBody(e.target.value)}
        onKeyDown={keys}
        className="box-border max-h-[70vh] min-h-48 w-full resize-y rounded-md border border-input bg-popover px-4 py-3 font-mono text-[13px] leading-[1.6] outline-none focus-visible:border-ring [field-sizing:content] [font-variant-ligatures:none]"
      />
      <div className="flex justify-end gap-2">
        <Button variant="outline" onClick={onCancel} title="Cancel (Esc)" className="border-input bg-transparent text-[13px]">
          Cancel
        </Button>
        <Button disabled={!ready} onClick={create} title="Create (Ctrl Enter)" className="text-[13px]">
          Create
        </Button>
      </div>
    </div>
  )
}

type ReaderProps = {
  issue: Issue
  run: Run | null
  listed: Set<number>
  onSelect: Props['onSelect']
  queuePosition: number
  queueLength: number
  onQueue: (n: number) => void
  onYolo: (n: number) => void
  onUnqueue: (n: number) => void
  triaging: boolean
  onTriage: (n: number) => void
  onOpenAgents: () => void
  onExplore: Props['onExplore']
  onEdit: Props['onEdit']
  onComment: Props['onComment']
  onAnswer: Props['onAnswer']
  onRemove: Props['onRemove']
}

function Reader({ issue, run, listed, onSelect, queuePosition, queueLength, onQueue, onYolo, onUnqueue, triaging, onTriage, onOpenAgents, onExplore, onEdit, onComment, onAnswer, onRemove }: ReaderProps) {
  const [editing, setEditing] = useState<'title' | 'body' | null>(null)
  const [draft, setDraft] = useState('')
  const [comment, setComment] = useState('')
  const [removing, setRemoving] = useState(false)
  const closeButton = useRef<HTMLButtonElement>(null)
  const cancelButton = useRef<HTMLButtonElement>(null)
  const dismiss = () => {
    setRemoving(false)
    closeButton.current?.focus()
  }
  const dialog = useRef<HTMLElement>(null)
  useEffect(() => {
    if (!removing) return
    cancelButton.current?.focus()
    const keys = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        setRemoving(false)
        closeButton.current?.focus()
        return
      }
      if (e.key !== 'Tab') return
      const buttons = dialog.current?.querySelectorAll('button')
      if (!buttons?.length) return
      const first = buttons[0]
      const last = buttons[buttons.length - 1]
      const at = document.activeElement
      if (!dialog.current?.contains(at) || (e.shiftKey && at === first) || (!e.shiftKey && at === last)) {
        e.preventDefault()
        ;(e.shiftKey ? last : first).focus()
      }
    }
    document.addEventListener('keydown', keys)
    return () => document.removeEventListener('keydown', keys)
  }, [removing])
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
  const queued = queuePosition >= 0
  const labels = [...(issue.yolo ? ['yolo'] : []), ...(issue.parent ? ['parent', ...issue.labels.map((l) => l.name).filter((n) => n !== 'fx: parent')] : issue.labels.map((l) => l.name))]
  const merged = issue.phase === 'merged'
  const where = issue.live ? 'running' : queued ? 'queued' : merged ? 'merged' : 'in backlog'
  const runText = run ? (run.step === 'failed' ? 'Failed' : run.driven || run.stop ? `Running · ${stateOf(run)}` : 'Stopped') : 'Running'
  return (
    <div className="mx-auto flex max-w-[760px] flex-col gap-4 px-6 pb-16 pt-4">
      <div className="flex flex-col gap-2 border-b border-input pb-6">
        <span className="text-[13px] text-muted-foreground">
          <a
            href={issue.url}
            target="_blank"
            rel="noreferrer"
            title={`Open issue #${issue.number}`}
            className="font-mono text-xs underline decoration-input underline-offset-[3px] hover:text-foreground"
          >
            #{issue.number}
          </a>{' '}
          · opened {ago(issue.createdAt)} ago by {issue.author.login} · {where}
        </span>
        <div className="flex flex-wrap items-start gap-x-4 gap-y-3">
          <div className="group flex min-w-0 flex-[1_1_320px] items-start gap-2">
            {editing === 'title' ? (
              <>
                <label htmlFor="f-title" className="sr-only">
                  Issue title
                </label>
                <input
                  id="f-title"
                  autoFocus
                  value={draft}
                  onChange={(e) => setDraft(e.target.value)}
                  onKeyDown={(e) => keys(e, true)}
                  className="-ml-[11px] box-border min-w-0 flex-1 rounded-md border border-ring bg-popover px-2 py-1 text-xl font-semibold leading-[1.3] tracking-[-0.02em] outline-none"
                />
                <Button size="icon" onClick={save} aria-label="Save" title="Save (Enter)">
                  <Check strokeWidth={2} />
                </Button>
                <Button variant="outline" size="icon" onClick={() => setEditing(null)} aria-label="Cancel" title="Cancel (Esc)" className="border-input bg-transparent">
                  <X strokeWidth={2} />
                </Button>
              </>
            ) : (
              <>
                <h1 onClick={() => start('title')} className="m-0 flex-1 cursor-text text-xl font-semibold leading-[1.15] tracking-[-0.02em]">
                  {issue.title}
                </h1>
                <Button variant="ghost" size="icon" onClick={() => start('title')} aria-label="Edit title" className="t-micro text-muted-foreground opacity-0 transition-opacity focus-visible:opacity-100 group-hover:opacity-100">
                  <Pencil strokeWidth={2} />
                </Button>
              </>
            )}
          </div>
          <div className="flex flex-wrap items-center gap-2">
            {!issue.parent && !issue.live && !queued && !merged &&
              (triaging ? (
                <span className="flex items-center gap-2 text-[13px] text-muted-foreground">
                  <span aria-hidden="true" className="size-2 rounded-full bg-foreground" />
                  Triaging…
                </span>
              ) : (
                <>
                  <Button onClick={() => onQueue(issue.number)} title="Queue (Q)" className="px-3 text-sm">
                    Queue
                  </Button>
                  <Button variant="outline" onClick={() => onTriage(issue.number)} className="border-input bg-transparent px-3 text-[13px]">
                    Triage
                  </Button>
                  <Button variant="outline" onClick={() => onYolo(issue.number)} title="Build now, skipping triage, the proposal and approval" className="border-input bg-transparent px-3 text-[13px]">
                    Yolo
                  </Button>
                </>
              ))}
            {issue.live && (
              <>
                <span className="mr-1 flex items-center gap-2 text-[13px] text-muted-foreground">
                  <span aria-hidden="true" className={`size-2 rounded-full ${run ? dot(run) : 'bg-foreground'}`} />
                  {runText}
                </span>
                <Button onClick={onOpenAgents} className="px-3 text-sm">
                  Open in Agents
                </Button>
              </>
            )}
            {issue.parent && (
              <Button onClick={() => onExplore(issue.number)} className="px-3 text-sm">
                Explore
              </Button>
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
                <Button variant="outline" onClick={() => onUnqueue(issue.number)} className="border-input bg-transparent px-3 text-[13px]">
                  Remove from queue
                </Button>
              </>
            )}
          </div>
        </div>
        {labels.length > 0 && (
          <div className="flex flex-wrap gap-2">
            {labels.map((name) => (
              <Label key={name} name={name} />
            ))}
          </div>
        )}
        <ReviewNeeded decision={issue.decision} />
      </div>

      {issue.parent && <ParentReader parent={issue.parent} listed={listed} onSelect={onSelect} />}

      <section aria-label="Description and comments" className="flex flex-col gap-3">
        <Post
          login={issue.author.login}
          at={issue.createdAt}
          action={
            editing !== 'body' && (
              <Button variant="ghost" size="icon" onClick={() => start('body')} aria-label="Edit description" className="t-micro -my-2 -mr-2 text-muted-foreground">
                <Pencil strokeWidth={2} />
              </Button>
            )
          }
        >
          {editing === 'body' ? (
            <>
              <label htmlFor="f-body" className="sr-only">
                Description, Markdown
              </label>
              <textarea
                id="f-body"
                autoFocus
                value={draft}
                onChange={(e) => setDraft(e.target.value)}
                onKeyDown={(e) => keys(e, false)}
                className="-mx-4 box-border max-h-[70vh] min-h-48 resize-y border-y border-border bg-transparent px-4 py-3 font-mono text-[13px] leading-[1.6] outline-none focus-visible:border-ring [field-sizing:content] [font-variant-ligatures:none]"
              />
              <div className="flex justify-end gap-2 pt-1">
                <Button variant="outline" onClick={() => setEditing(null)} title="Cancel (Esc)" className="border-input bg-transparent text-[13px]">
                  Cancel
                </Button>
                <Button onClick={save} title="Save (Ctrl Enter)" className="text-[13px]">
                  Save
                </Button>
              </div>
            </>
          ) : (
            <Markdown text={issue.body} className="text-sm leading-[1.6]" />
          )}
        </Post>
        {issue.comments.map((c, at) => (
          <Post key={at} login={c.author.login} at={c.createdAt}>
            <Markdown text={c.body} className="text-sm leading-[1.5]" />
          </Post>
        ))}
        {issue.questions.length > 0 && !triaging && (
          <Questions key={JSON.stringify(issue.questions)} questions={issue.questions} onAnswer={(answers) => onAnswer(issue.number, answers, issue.questions.map((q) => q.question))} />
        )}
        <div className="grid grid-cols-[32px_minmax(0,1fr)] gap-3">
          <Avatar login="Y" />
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
        {!issue.live && (
          <>
            <hr className="border-border" />
            <div className="flex justify-end">
              <Button ref={closeButton} variant="ghost" onClick={() => setRemoving(true)} className="px-3 text-[13px] text-muted-foreground">
                Close
              </Button>
            </div>
          </>
        )}
      </section>
      {removing && !issue.live &&
        createPortal(
          <div
            onClick={dismiss}
            className="fixed inset-0 z-50 flex items-center justify-center bg-[var(--scrim)]"
          >
            <section
              ref={dialog}
              role="dialog"
              aria-modal="true"
              aria-labelledby="close-title"
              onClick={(e) => e.stopPropagation()}
              className="flex w-full max-w-sm flex-col gap-4 rounded-lg border border-input bg-card p-5 shadow-[var(--shadow-lg)]"
            >
              <div className="flex flex-col gap-1">
                <h2 id="close-title" className="text-sm font-semibold">
                  Close this issue?
                </h2>
                <p className="text-[13px] text-muted-foreground">It closes on GitHub as not planned.</p>
              </div>
              <div className="flex justify-end gap-2">
                <Button ref={cancelButton} variant="outline" onClick={dismiss} className="border-input bg-transparent text-[13px]">
                  Cancel
                </Button>
                <Button onClick={() => onRemove(issue.number).then((ok) => ok || dismiss())} className="text-[13px]">
                  Close
                </Button>
              </div>
            </section>
          </div>,
          document.body,
        )}
    </div>
  )
}

function Avatar({ login }: { login: string }) {
  return (
    <span aria-hidden="true" className="flex size-8 items-center justify-center rounded-full bg-muted text-xs font-semibold">
      {login.slice(0, 1).toUpperCase()}
    </span>
  )
}

function Post({ login, at, action, children }: { login: string; at: string; action?: React.ReactNode; children: React.ReactNode }) {
  return (
    <div className="grid grid-cols-[32px_minmax(0,1fr)] gap-3">
      <Avatar login={login} />
      <div className="flex min-w-0 flex-col gap-1 rounded-md border border-border bg-card px-4 py-3">
        <span className="flex items-center gap-2 text-xs text-muted-foreground">
          <span className="flex-1">
            <strong className="font-semibold text-foreground">{login}</strong>
            {at && ` · ${ago(at)} ago`}
          </span>
          {action}
        </span>
        {children}
      </div>
    </div>
  )
}
