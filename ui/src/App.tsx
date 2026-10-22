import { useState } from 'react'
import { Activity } from '@/components/Activity'
import { Header } from '@/components/Header'
import { Issues } from '@/components/Issues'
import { useEvents } from '@/lib/events'
import { inBacklog, useIssues } from '@/lib/issues'
import { useKeys } from '@/lib/keys'
import { useTheme } from '@/lib/theme'

export type View = 'issues' | 'agents'

export function App() {
  const [view, setView] = useState<View>('issues')
  const [dark, toggleTheme] = useTheme()
  const { repo, issues, error, reload, act } = useIssues()
  const activity = useEvents(reload)
  const [picked, setPicked] = useState<number | null>(null)
  const backlog = issues.filter(inBacklog)
  const selected = picked ?? backlog[0]?.number ?? null
  const titles = new Map(issues.map((i) => [i.number, i.title]))

  const queue = (n: number) => act(`issues/${n}/queue`, 'POST')
  const unqueue = (n: number) => act(`issues/${n}/queue`, 'DELETE')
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

  return (
    <div className="flex min-h-screen flex-col">
      <Header
        repo={repo}
        view={view}
        onView={setView}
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
          <section aria-label="Agents" className={`layer layer-agents bg-floor ${view === 'agents' ? '' : 'is-away'}`} />
          <section aria-label="Issues" className={`layer layer-issues overflow-auto bg-background ${view === 'issues' ? '' : 'is-away'}`}>
            <Issues
              issues={issues}
              selected={selected}
              onSelect={setPicked}
              onQueue={queue}
              onUnqueue={unqueue}
              onOpenAgents={() => setView('agents')}
            />
          </section>
        </div>
        <Activity events={activity.events} titles={titles} open={activity.open} onClose={activity.toggle} />
      </div>
    </div>
  )
}
