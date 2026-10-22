import { useCallback, useEffect, useState } from 'react'
import { Activity } from '@/components/Activity'
import { Header } from '@/components/Header'
import { Issues } from '@/components/Issues'
import { Running } from '@/components/Running'
import { useEvents } from '@/lib/events'
import { inBacklog, inQueue, useIssues } from '@/lib/issues'
import { useKeys } from '@/lib/keys'
import { needsYou, useRuns } from '@/lib/runs'
import { useTheme } from '@/lib/theme'

export type View = 'issues' | 'agents'

export function App() {
  const [view, setView] = useState<View>('issues')
  const [dark, toggleTheme] = useTheme()
  const { repo, issues, error, reload, act } = useIssues()
  const { limit, running, runs, reload: reloadRuns } = useRuns()
  const refetch = useCallback(() => {
    reload()
    reloadRuns()
  }, [reload, reloadRuns])
  useEffect(() => {
    const timer = setInterval(refetch, 60_000)
    window.addEventListener('focus', refetch)
    return () => {
      clearInterval(timer)
      window.removeEventListener('focus', refetch)
    }
  }, [refetch])
  const activity = useEvents(refetch)
  const [picked, setPicked] = useState<number | null>(null)
  const backlog = issues.filter(inBacklog)
  const selected = picked ?? backlog[0]?.number ?? null
  const titles = new Map(issues.map((i) => [i.number, i.title]))

  const queue = (n: number) => act(`issues/${n}/queue`, 'POST')
  const unqueue = (n: number) => act(`issues/${n}/queue`, 'DELETE')
  const resume = (n: number) => act(`runs/${n}/resume`, 'POST').then(reloadRuns)
  const setLimit = (n: number) => act(`limit/${n}`, 'POST').then(reloadRuns)
  const at = backlog.findIndex((i) => i.number === selected)
  const move = (by: number) => {
    const next = backlog[Math.min(backlog.length - 1, Math.max(0, at + by))]
    if (next) setPicked(next.number)
  }

  useKeys({
    '1': () => setView('issues'),
    '2': () => setView('agents'),
    a: activity.toggle,
    j: () => view === 'issues' && move(1),
    k: () => view === 'issues' && move(-1),
    q: () => view === 'issues' && at >= 0 && selected !== null && queue(selected),
  })

  const panel = (queueOpen: boolean) => (
    <Running
      runs={runs}
      queue={issues.filter(inQueue)}
      titles={titles}
      limit={limit}
      running={running}
      selected={selected}
      queueOpen={queueOpen}
      onSelect={setPicked}
      onLimit={setLimit}
      onResume={resume}
    />
  )

  return (
    <div className="flex min-h-screen flex-col">
      <Header
        repo={repo}
        view={view}
        onView={setView}
        needsYou={runs.filter(needsYou).length}
        dark={dark}
        onTheme={toggleTheme}
        activityOpen={activity.open}
        unseen={activity.unseen}
        onActivity={activity.toggle}
      />
      {error && (
        <p role="alert" className="m-0 border-b border-input bg-muted px-6 py-2 text-[13px]">
          {error}
        </p>
      )}
      <div className="relative flex min-h-[720px] flex-1">
        <div className="stage relative flex min-w-0 flex-1 overflow-hidden">
          <section aria-label="Agents" className={`layer layer-agents bg-floor ${view === 'agents' ? '' : 'is-away'}`}>
            <nav
              aria-label="Running and queue"
              className="absolute left-4 top-4 box-border flex max-h-[calc(100%-96px)] w-[320px] max-w-[calc(100%-32px)] flex-col gap-2 overflow-y-auto overflow-x-hidden rounded-lg border border-input bg-background p-3"
            >
              {panel(false)}
            </nav>
          </section>
          <section aria-label="Issues" className={`layer layer-issues overflow-auto bg-background ${view === 'issues' ? '' : 'is-away'}`}>
            <div className="flex min-h-full flex-wrap items-stretch">
              <Issues
                issues={issues}
                runs={runs}
                selected={selected}
                onSelect={setPicked}
                onQueue={queue}
                onUnqueue={unqueue}
                onOpenAgents={() => setView('agents')}
              />
              <aside
                aria-label="Running and queue"
                className="box-border flex min-w-0 max-w-[340px] flex-[1_1_280px] flex-col gap-2 border-l border-input bg-muted px-3 py-4"
              >
                {panel(true)}
              </aside>
            </div>
          </section>
        </div>
        <Activity events={activity.events} titles={titles} open={activity.open} onClose={activity.toggle} />
      </div>
    </div>
  )
}
