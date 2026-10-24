import { Maximize2, Minimize2, X } from 'lucide-react'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import type { Issue } from '@/lib/issues'
import { dot, LANES, stateOf, type Run } from '@/lib/runs'

export type Decide = (action: string, fields?: Record<string, string>) => void

type Question = { question: string; options: string[]; recommended: string | null }

const laneNames = ['Propose', 'Build', 'Check', 'Review', 'Merge']

export function latestMessage(run: Run): string {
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
  if (run.stop === 'checkpoint') return { label: 'Go on', action: 'go_on' }
  if (run.stop === 'merge') return { label: 'Merge', action: 'merge' }
  return null
}

type HeaderProps = { run: Run; issue: Issue | undefined; expanded: boolean; onExpand: () => void; onClose: () => void; action?: React.ReactNode; children?: React.ReactNode }

export function PanelHeader({ run, issue, expanded, onExpand, onClose, action, children }: HeaderProps) {
  return (
    <div className="flex min-h-14 flex-wrap items-center gap-2 border-b border-border py-2 pl-4 pr-3">
      <a
        href={issue?.url}
        target="_blank"
        rel="noreferrer"
        title={`Open issue #${run.number}`}
        className="font-mono text-xs text-muted-foreground underline decoration-input underline-offset-[3px] hover:text-foreground"
      >
        #{run.number}
      </a>
      {children}
      <span className="ml-auto flex items-center gap-2">
        {action}
        <Button variant="outline" size="icon" onClick={onExpand} aria-label={expanded ? 'Back to panel' : 'Open workspace'} title={expanded ? 'Back to panel (E)' : 'Open workspace (E)'} className="border-input bg-transparent">
          {expanded ? <Minimize2 strokeWidth={2} /> : <Maximize2 strokeWidth={2} />}
        </Button>
        <Button variant="outline" size="icon" onClick={onClose} aria-label="Close" title="Close (Esc)" className="border-input bg-transparent">
          <X strokeWidth={2} />
        </Button>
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
      <div className="flex flex-col gap-4 px-4 pb-5 pt-4">
        <div className="flex flex-col gap-2">
          <h2 className="m-0 text-xl font-semibold leading-[1.25] tracking-[-0.015em]">{issue?.title ?? run.branch}</h2>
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
        <Actions run={run} onDecide={onDecide} onResume={onResume} />
      </div>
    </aside>
  )
}

function Actions({ run, onDecide, onResume }: { run: Run; onDecide: Decide; onResume: () => void }) {
  if (run.driven) return null
  return <Choices run={run} onDecide={onDecide} onResume={onResume} />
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
  const [writing, setWriting] = useState(false)
  return (
    <div className="flex flex-col gap-2">
      {q.options.map((o) => (
        <Button key={o} variant="outline" onClick={() => onDecide('answer', { answer: o })} className="h-auto justify-start whitespace-normal border-input bg-transparent py-2 text-left text-[13px]">
          {o}
          {o === q.recommended && <span className="text-muted-foreground"> · recommended</span>}
        </Button>
      ))}
      {writing ? (
        <Field
          label="Answer"
          placeholder="In your own words"
          onSend={(answer) => {
            onDecide('answer', { answer })
            setWriting(false)
          }}
          onCancel={() => setWriting(false)}
        />
      ) : (
        <Button variant="ghost" onClick={() => setWriting(true)} className="justify-start text-[13px] text-muted-foreground">
          Answer in your own words
        </Button>
      )}
    </div>
  )
}

function Choices({ run, onDecide, onResume }: { run: Run; onDecide: Decide; onResume: () => void }) {
  const [mode, setMode] = useState<'revise' | 'message' | 'drop' | 'merge' | null>(null)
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
  if (run.step === 'failed') {
    return (
      <div className="flex flex-col gap-3">
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" onClick={() => open('drop')} className="border-input bg-transparent text-[13px]">
            Drop
          </Button>
        </div>
        {mode === 'drop' && (
          <div className="flex items-center justify-between gap-2 text-[13px]">
            <span>Throw this change away?</span>
            <Button onClick={() => onDecide('drop')} className="text-[13px]">
              Drop
            </Button>
          </div>
        )}
      </div>
    )
  }
  if (!run.stop) {
    return (
      <div className="flex flex-wrap gap-2">
        <Button onClick={onResume} className="text-[13px]">
          Resume
        </Button>
      </div>
    )
  }
  if (run.stop === 'ask') return <Ask run={run} onDecide={onDecide} />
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
        {run.stop === 'approve' && (
          <Button variant="ghost" onClick={() => open('drop')} aria-pressed={mode === 'drop'} className="text-[13px] text-muted-foreground">
            Drop
          </Button>
        )}
      </div>
      {mode === 'revise' && field('Send notes', 'revise', 'notes', 'What should change?')}
      {mode === 'message' && field('Save message', 'message', 'message', 'type(scope): subject', String(run.detail ?? ''))}
      {mode === 'drop' && (
        <div className="flex items-center justify-between gap-2 text-[13px]">
          <span>Throw this change away?</span>
          <Button onClick={() => onDecide('drop')} className="text-[13px]">
            Drop
          </Button>
        </div>
      )}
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
