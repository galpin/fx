import { Maximize2, Minimize2, X } from 'lucide-react'
import { tool } from '@/components/Controls'
import { Label } from '@/components/Label'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import type { Issue } from '@/lib/issues'
import { dot, LANES, stateOf, type Run } from '@/lib/runs'

export type Decide = (action: string, fields?: Record<string, string>) => void

type Question = { question: string; options: string[]; recommended: string | null }

const laneNames = ['Propose', 'Build', 'Check', 'Review', 'Merge']

function latestMessage(run: Run): string {
  if (run.stop === 'approve') return run.summary
  if (run.stop === 'ask') return (run.detail as Question).question
  if (run.stop === 'merge') return String(run.detail ?? '').split('\n')[0]
  if (run.step === 'failed') return String(run.detail ?? '')
  const last = run.attempts[run.attempts.length - 1]
  if (!last) return ''
  return last.outcome ? last.summary ?? '' : `${last.stage} started on ${last.model}`
}

export function Status({ run }: { run: Run }) {
  return (
    <span className="flex items-center gap-2 text-[13px]">
      <span aria-hidden="true" className={`size-2 rounded-full ${dot(run)}`} />
      {stateOf(run)}
    </span>
  )
}

export function mainAction(run: Run): { label: string; action: string } | null {
  if (run.stop === 'approve') return { label: 'Approve', action: 'approve' }
  if (run.stop === 'ask') return { label: 'Answer', action: 'answer' }
  if (run.stop === 'checkpoint') return { label: 'Go on', action: 'go_on' }
  if (run.stop === 'merge') return { label: 'Merge', action: 'merge' }
  return null
}

type HeaderProps = { run: Run; issue: Issue | undefined; expanded: boolean; onExpand: () => void; onClose: () => void; children?: React.ReactNode }

export function PanelHeader({ run, issue, expanded, onExpand, onClose, children }: HeaderProps) {
  return (
    <div className="flex min-h-10 flex-wrap items-center gap-2 border-b border-border py-1 pl-4 pr-1.5">
      <a
        href={issue?.url}
        target="_blank"
        rel="noreferrer"
        title={`Open issue #${run.number}`}
        className="font-mono text-xs text-muted-foreground underline decoration-input underline-offset-[3px] hover:text-foreground"
      >
        #{run.number}
      </a>
      {run.yolo && <Label name="yolo" />}
      {children}
      <span className="ml-auto flex items-center gap-2">
        <button type="button" onClick={onExpand} aria-label={expanded ? 'Back to panel' : 'Open workspace'} title={expanded ? 'Back to panel (E)' : 'Open workspace (E)'} className={tool}>
          {expanded ? <Minimize2 strokeWidth={2} /> : <Maximize2 strokeWidth={2} />}
        </button>
        <button type="button" onClick={onClose} aria-label="Close" title="Close (Esc)" className={tool}>
          <X strokeWidth={2} />
        </button>
      </span>
    </div>
  )
}

type Props = { run: Run; issue: Issue | undefined; onExpand: () => void; onClose: () => void; onDecide: Decide; onResume: () => void }

export function AgentPanel({ run, issue, onExpand, onClose, onDecide, onResume }: Props) {
  const lane = run.lane ? LANES.indexOf(run.lane) : -1
  const message = latestMessage(run)
  return (
    <aside aria-label="Agent detail" className="flex min-h-0 w-[360px] max-w-full flex-col overflow-y-auto overflow-x-hidden">
      <PanelHeader run={run} issue={issue} expanded={false} onExpand={onExpand} onClose={onClose} />
      <div className="flex flex-col gap-3 px-4 pb-4 pt-3">
        <div className="flex flex-col gap-2">
          <h2 className="m-0 text-base font-semibold leading-[1.3]">{issue?.title ?? run.branch}</h2>
          <Status run={run} />
        </div>
        <div className="grid grid-cols-5 gap-2">
          {laneNames.map((name, i) => (
            <div key={name} className="flex flex-col gap-2">
              <div className="h-1 overflow-hidden rounded-[2px] bg-input">
                <div className="h-1 bg-foreground" style={{ width: i < lane ? '100%' : i === lane ? '50%' : '0' }} />
              </div>
              <span className={`text-xs ${i === lane ? 'text-foreground' : 'text-muted-foreground'}`}>{name}</span>
            </div>
          ))}
        </div>
        {message && (
          <div className="box-border flex min-w-0 max-w-full flex-col gap-2 rounded-[12px_12px_12px_4px] border border-border bg-popover px-3 py-2.5 text-[13px] leading-[1.45]">
            <span className="whitespace-pre-wrap break-words">{message}</span>
          </div>
        )}
        <Actions run={run} onExpand={onExpand} onDecide={onDecide} onResume={onResume} />
      </div>
    </aside>
  )
}

type ActionProps = { run: Run; onExpand: () => void; onDecide: Decide; onResume: () => void }

export function DrivenNote() {
  return <span className="text-[13px] text-muted-foreground">Waiting for an answer in the terminal (fx go)</span>
}

function Actions({ run, onExpand, onDecide, onResume }: ActionProps) {
  if (run.driven) return run.stop ? <DrivenNote /> : null
  return <Choices run={run} onExpand={onExpand} onDecide={onDecide} onResume={onResume} />
}

function Field({ label, placeholder, initial = '', onSend, onCancel }: { label: string; placeholder: string; initial?: string; onSend: (text: string) => void; onCancel: () => void }) {
  const [text, setText] = useState(initial)
  return (
    <div className="flex flex-col gap-2">
      <label htmlFor="f-decide" className="sr-only">
        {label}
      </label>
      <textarea
        id="f-decide"
        autoFocus
        rows={3}
        value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'Enter' && (e.metaKey || e.ctrlKey) && text.trim()) onSend(text)
          if (e.key === 'Escape') onCancel()
        }}
        placeholder={placeholder}
        className="box-border w-full resize-y rounded-md border border-input bg-popover px-3 py-2 text-sm leading-[1.5]"
      />
      <div className="flex justify-end gap-2">
        <Button variant="outline" onClick={onCancel} className="border-input bg-transparent text-[13px]">
          Cancel
        </Button>
        <Button onClick={() => onSend(text)} disabled={!text.trim()} className="text-[13px]">
          {label}
        </Button>
      </div>
    </div>
  )
}

export function Ask({ run, onDecide }: { run: Run; onDecide: Decide }) {
  const q = run.detail as Question
  const [choice, setChoice] = useState(q.recommended ?? '')
  const [text, setText] = useState('')
  const answer = text.trim() || choice
  const send = () => answer && onDecide('answer', { answer })
  return (
    <div className="mx-auto flex w-full max-w-[680px] flex-col gap-5 px-10 py-8">
      <p className="m-0 whitespace-pre-wrap break-words text-base leading-[1.5]">{q.question}</p>
      <fieldset className="m-0 flex flex-col gap-2 border-0 p-0">
        <legend className="sr-only">Options</legend>
        {q.options.map((o) => {
          const picked = !text.trim() && choice === o
          return (
            <label
              key={o}
              className={`t-micro flex cursor-pointer items-center gap-3 rounded-md border px-3 py-2.5 text-sm transition-[background,border-color] has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-ring ${
                picked ? 'border-foreground bg-muted' : 'border-input bg-background hover:bg-muted'
              }`}
            >
              <input
                type="radio"
                name="answer"
                value={o}
                checked={picked}
                onChange={() => {
                  setChoice(o)
                  setText('')
                }}
                className="sr-only"
              />
              <span aria-hidden="true" className={`flex size-4 flex-none items-center justify-center rounded-full border ${picked ? 'border-foreground' : 'border-muted-foreground'}`}>
                {picked && <span className="size-2 rounded-full bg-foreground" />}
              </span>
              <span className="min-w-0 flex-1 break-words">{o}</span>
              {o === q.recommended && <span className="flex-none text-xs text-muted-foreground">Recommended</span>}
            </label>
          )
        })}
      </fieldset>
      <div className="flex flex-col gap-2">
        <label htmlFor="f-answer" className="text-[13px] font-medium">
          Or in your own words
        </label>
        <textarea
          id="f-answer"
          rows={3}
          value={text}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) send()
          }}
          className="box-border w-full resize-y rounded-md border border-input bg-background px-3 py-2 text-sm leading-[1.5]"
        />
      </div>
      <div className="flex justify-end">
        <Button onClick={send} disabled={!answer} className="text-[13px]">
          Answer
        </Button>
      </div>
    </div>
  )
}

function DropConfirm({ onDecide }: { onDecide: Decide }) {
  return (
    <div className="flex items-center justify-between gap-2 text-[13px]">
      <span>Throw this change away?</span>
      <Button onClick={() => onDecide('drop')} className="text-[13px]">
        Drop
      </Button>
    </div>
  )
}

function Choices({ run, onExpand, onDecide, onResume }: ActionProps) {
  const [mode, setMode] = useState<'revise' | 'resume' | 'message' | 'drop' | 'merge' | null>(null)
  const open = (next: typeof mode) => setMode(mode === next ? null : next)
  const send = (action: string, key: string) => (text: string) => {
    onDecide(action, { [key]: text })
    setMode(null)
  }
  const field = (label: string, action: string, key: string, placeholder: string, initial?: string) => (
    <Field label={label} placeholder={placeholder} initial={initial} onSend={send(action, key)} onCancel={() => setMode(null)} />
  )
  const revise = (
    <Button variant="outline" onClick={() => open('revise')} aria-pressed={mode === 'revise'} className="border-input bg-transparent text-[13px]">
      Revise
    </Button>
  )
  const dropButton = (variant: 'outline' | 'ghost') => (
    <Button
      variant={variant}
      onClick={() => open('drop')}
      aria-pressed={mode === 'drop'}
      className={variant === 'outline' ? 'border-input bg-transparent text-[13px]' : 'text-[13px] text-muted-foreground'}
    >
      Drop
    </Button>
  )
  const dropConfirm = mode === 'drop' && <DropConfirm onDecide={onDecide} />
  if (run.step === 'failed') {
    return (
      <div className="flex flex-col gap-3">
        <div className="flex flex-wrap gap-2">
          <Button onClick={() => open('resume')} aria-pressed={mode === 'resume'} className="text-[13px]">
            Resume
          </Button>
          {dropButton('outline')}
        </div>
        {mode === 'resume' && field('Resume with notes', 'resume', 'notes', 'What should it do differently?')}
        {dropConfirm}
      </div>
    )
  }
  if (!run.stop) {
    return (
      <div className="flex flex-col gap-3">
        <div className="flex flex-wrap gap-2">
          <Button onClick={onResume} className="text-[13px]">
            Resume
          </Button>
          {dropButton('ghost')}
        </div>
        {dropConfirm}
      </div>
    )
  }
  if (run.stop === 'ask') {
    return (
      <div className="flex flex-col gap-3">
        <div className="flex flex-wrap gap-2">
          <Button onClick={onExpand} className="text-[13px]">
            Answer
          </Button>
          {dropButton('ghost')}
        </div>
        {dropConfirm}
      </div>
    )
  }
  const main = mainAction(run)
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap gap-2">
        {main && (
          <Button onClick={() => (main.action === 'merge' ? open('merge') : onDecide(main.action))} aria-pressed={mode === 'merge'} className="text-[13px]">
            {main.label}
          </Button>
        )}
        {run.stop === 'merge' && (
          <Button variant="outline" onClick={() => open('message')} aria-pressed={mode === 'message'} className="border-input bg-transparent text-[13px]">
            Edit message
          </Button>
        )}
        {revise}
        {dropButton('ghost')}
      </div>
      {mode === 'revise' && field('Send notes', 'revise', 'notes', 'What should change?')}
      {mode === 'message' && field('Save message', 'message', 'message', 'type(scope): subject', String(run.detail ?? ''))}
      {dropConfirm}
      {mode === 'merge' && (
        <div className="flex flex-col gap-2 text-[13px]">
          <div className="flex items-center justify-between gap-2">
            <span>Merge as one commit?</span>
            <Button onClick={() => onDecide('merge')} className="text-[13px]">
              Merge
            </Button>
          </div>
          <pre className="m-0 whitespace-pre-wrap rounded-sm bg-code px-2.5 py-2 font-mono text-xs leading-[1.6] text-code-foreground">{String(run.detail ?? '')}</pre>
        </div>
      )}
    </div>
  )
}
