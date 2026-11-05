import { useState } from 'react'
import { Ask, DrivenNote, PanelHeader, Status, mainAction, type Decide } from '@/components/AgentPanel'
import { Changes, summarise, useDiff } from '@/components/Changes'
import { Spec } from '@/components/Spec'
import { Terminal } from '@/components/Terminal'
import { Button } from '@/components/ui/button'
import type { Issue } from '@/lib/issues'
import type { Run } from '@/lib/runs'

type Tab = 'Question' | 'Spec' | 'Changes' | 'Terminal'

type Props = { run: Run; issue: Issue | undefined; version: number; onCollapse: () => void; onClose: () => void; onDecide: Decide; onResume: () => void }

export function Workspace({ run, issue, version, onCollapse, onClose, onDecide, onResume }: Props) {
  const asking = !run.driven && run.stop === 'ask'
  const tabs: Tab[] = asking ? ['Question', 'Spec', 'Changes', 'Terminal'] : ['Spec', 'Changes', 'Terminal']
  const [tab, setTab] = useState<Tab>(asking ? 'Question' : 'Spec')
  const [wasAsking, setWasAsking] = useState(asking)
  if (asking !== wasAsking) {
    setWasAsking(asking)
    setTab(asking ? 'Question' : tab === 'Question' ? 'Spec' : tab)
  }
  // The shell starts the first time the tab shows, not for every workspace opened.
  const [shellSeen, setShellSeen] = useState(false)
  const held = run.driven && run.stop !== null
  const action = run.driven || run.step === 'failed' || tab === 'Question' ? null : run.stop ? mainAction(run) : { label: 'Resume', action: 'resume' }
  const click = (a: string) => {
    if (a === 'approve') {
      onDecide(a)
      onCollapse()
    } else if (a === 'merge') onCollapse()
    else if (a === 'resume') onResume()
    else if (a === 'answer') setTab('Question')
    else onDecide(a)
  }
  const diff = useDiff(run.number, version, run.driven)
  const summary = summarise(diff.files)
  return (
    <div role="dialog" aria-label="Workspace" className="flex h-full w-full flex-col overflow-hidden">
      <PanelHeader
        run={run}
        issue={issue}
        expanded
        onExpand={onCollapse}
        onClose={onClose}
      >
        <h2 className="m-0 min-w-0 flex-[0_1_auto] truncate text-sm font-semibold">{issue?.title ?? run.branch}</h2>
        <span className="flex-[0_0_auto] text-muted-foreground">
          <Status run={run} />
        </span>
        {summary.files > 0 && (
          <>
            <span aria-hidden="true" className="text-input">·</span>
            <span aria-label={`${summary.files} files changed, ${summary.adds} added, ${summary.dels} removed`} className="flex flex-[0_0_auto] gap-2 whitespace-nowrap text-[13px] text-muted-foreground tabular-nums">
              {summary.files} {summary.files === 1 ? 'file' : 'files'} <span className="text-diff-add-foreground">+{summary.adds}</span>
              <span className="text-diff-del-foreground">−{summary.dels}</span>
            </span>
          </>
        )}
      </PanelHeader>
      <div className="flex min-h-9 items-stretch border-b border-border pl-2 pr-4">
        <div role="tablist" aria-label="Workspace views" className="flex items-stretch gap-1">
          {tabs.map((t) => (
            <button
              key={t}
              role="tab"
              type="button"
              aria-selected={tab === t}
              onClick={() => {
                setTab(t)
                if (t === 'Terminal') setShellSeen(true)
              }}
              className={`-mb-px flex min-h-9 items-center gap-2 border-b-2 px-2.5 text-[13px] ${
                tab === t ? 'border-foreground font-medium text-foreground' : 'border-transparent text-muted-foreground'
              }`}
            >
              {t}
              {t === 'Question' && <span aria-hidden="true" className="size-2 rounded-full bg-signal" />}
            </button>
          ))}
        </div>
      </div>
      <div role="tabpanel" aria-label={tab} className="flex min-h-0 flex-1 flex-col overflow-auto bg-card">
        {tab === 'Question' && <Ask key={JSON.stringify(run.detail)} run={run} onDecide={onDecide} />}
        {tab === 'Spec' && <Spec number={run.number} version={version} />}
        {tab === 'Changes' && <Changes files={diff.files} recent={diff.recent} />}
        {shellSeen && (
          <div className={tab === 'Terminal' ? 'contents' : 'hidden'}>
            <Terminal route={`runs/${run.number}/shell`} />
          </div>
        )}
      </div>
      {(action || held) && (
        <div className="flex items-center justify-end gap-4 border-t border-border px-4 py-3">
          {run.pull && (
            <a href={run.pull} target="_blank" rel="noreferrer" className="shrink-0 text-[13px] text-muted-foreground underline decoration-input underline-offset-[3px] hover:text-foreground">
              PR-{run.pull.split('/').pop()}
            </a>
          )}
          {held ? (
            <DrivenNote />
          ) : (
            action && (
              <Button onClick={() => click(action.action)} className="text-[13px]">
                {action.label}
              </Button>
            )
          )}
        </div>
      )}
    </div>
  )
}
