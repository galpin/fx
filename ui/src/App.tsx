import { X } from 'lucide-react'
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { CommandBar } from '@/components/CommandBar'
import { Activity } from '@/components/Activity'
import { Explore } from '@/components/Explore'
import { Agents } from '@/components/Agents'
import { AgentPanel } from '@/components/AgentPanel'
import { Workspace } from '@/components/Workspace'
import { Dialog, dialogBox, Scrim, tool, Views } from '@/components/Controls'
import { Issues } from '@/components/Issues'
import { Running } from '@/components/Running'
import { Terminal } from '@/components/Terminal'
import { Exploring } from '@/components/Exploring'
import { useSessions, type Summary } from '@/lib/explore'
import { useEvents } from '@/lib/events'
import { inQueue, useIssues } from '@/lib/issues'
import { useKeys } from '@/lib/keys'
import { needsYou, useRuns, working } from '@/lib/runs'
import { useTheme } from '@/lib/theme'

export type View = 'issues' | 'agents'

export function App() {
  const [view, setView] = useState<View>('issues')
  const [dark, toggleTheme] = useTheme()
  const { repo, issues, loaded: issuesLoaded, error: issuesError, reload, act, create, begin } = useIssues()
  const { limit, running, runs, loaded: runsLoaded, error: runsError, reload: reloadRuns } = useRuns()
  const error = issuesError || runsError
  useEffect(() => {
    document.title = repo ? `${repo} - fx` : 'fx'
  }, [repo])
  const { sessions, reload: reloadSessions } = useSessions()
  const refetch = useCallback(() => {
    reload()
    reloadRuns()
    reloadSessions()
  }, [reload, reloadRuns, reloadSessions])
  const holding = runs.some((r) => r.driven && r.stop !== null)
  useEffect(() => {
    const timer = setInterval(refetch, holding ? 1_000 : 60_000)
    window.addEventListener('focus', refetch)
    return () => {
      clearInterval(timer)
      window.removeEventListener('focus', refetch)
    }
  }, [refetch, holding])
  const activity = useEvents(refetch)
  const [picked, setPicked] = useState<number | null>(null)
  const [composing, setComposing] = useState(false)
  const [adding, setAdding] = useState(false)
  // `id` stays the session's first key, so the workspace is not remounted when its parent appears.
  const [exploring, setExploring] = useState<{ id: string; route: string; number: number | null } | null>(null)
  const queued = issues.filter(inQueue)
  const selected = picked ?? issues[0]?.number ?? null
  const titles = new Map(issues.map((i) => [i.number, i.title]))
  const partOf = new Map(issues.flatMap((i) => (i.partOf === undefined ? [] : [[i.number, i.partOf] as const])))

  const createAndSelect = async (fields: { title: string; body: string }) => {
    const n = await create(fields)
    if (n !== null) setPicked(n)
    return n !== null
  }
  const queue = (n: number) => act(`issues/${n}/queue`, 'POST')
  const yolo = (n: number) => act(`issues/${n}/yolo`, 'POST')
  const unqueue = (n: number) => act(`issues/${n}/queue`, 'DELETE')
  const [triaging, setTriaging] = useState<number[]>([])
  const track = async (n: number, run: () => Promise<unknown>) => {
    setTriaging((t) => [...t, n])
    try {
      await run()
    } finally {
      setTriaging((t) => t.filter((m) => m !== n))
    }
  }
  const triage = (n: number) => track(n, () => act(`issues/${n}/triage`, 'POST'))
  const answer = (n: number, answers: string[], questions: string[]) =>
    act(`issues/${n}/answers`, 'POST', { answers, questions }).then((ok) => {
      if (ok) triage(n)
      return ok
    })
  const explore = (n: number) =>
    act(`issues/${n}/explore`, 'POST').then((ok) => {
      if (!ok) return
      setExploring({ id: `${n}`, route: `issues/${n}/explore`, number: n })
      reloadSessions()
    })
  const beginExplore = (idea?: string) =>
    begin(idea).then((key) => {
      if (!key) return
      setExploring({ id: key, route: `explore/${key}`, number: null })
      reloadSessions()
    })
  const openSession = (s: Summary) =>
    setExploring({ id: s.key, route: s.number === null ? `explore/${s.key}` : `issues/${s.number}/explore`, number: s.number })
  const hideExplore = () => {
    setExploring(null)
    reloadSessions()
  }
  const parentFound = useCallback(
    (n: number) => {
      if (!exploring || exploring.number !== null) return
      setExploring({ ...exploring, route: `issues/${n}/explore`, number: n })
      reload()
      reloadSessions()
    },
    [exploring, reload, reloadSessions],
  )
  const closeExplore = async (route: string) => {
    const ok = await act(route, 'DELETE')
    if (ok) hideExplore()
    return ok
  }
  const resume = (n: number) => act(`runs/${n}/resume`, 'POST').then(reloadRuns)
  const setLimit = (n: number) => act(`limit/${n}`, 'POST').then(reloadRuns)
  const decide = (n: number) => (action: string, fields: Record<string, string> = {}) =>
    act(`runs/${n}/decide`, 'POST', { action, ...fields }).then(reloadRuns)

  const focused = view === 'agents' ? (runs.find((r) => r.number === selected) ?? null) : null
  const focusedIssue = focused ? issues.find((i) => i.number === focused.number) : undefined
  const [expanded, setExpanded] = useState(false)
  const [closing, setClosing] = useState(false)
  const growRef = useRef<HTMLDivElement>(null)
  const panelRef = useRef<HTMLDivElement>(null)
  const boxRef = useRef<HTMLDivElement>(null)
  useLayoutEffect(() => {
    const layer = growRef.current
    const panel = panelRef.current
    const box = boxRef.current
    if (!layer || !panel || !box) return
    const outer = layer.getBoundingClientRect()
    const clip = (el: HTMLElement) => {
      const r = el.getBoundingClientRect()
      return { clipPath: `inset(${r.top - outer.top}px ${outer.right - r.right}px ${outer.bottom - r.bottom}px ${r.left - outer.left}px round 12px)` }
    }
    const style = getComputedStyle(layer)
    const frames = [clip(panel), clip(box)]
    const run = layer.animate(expanded ? frames : frames.reverse(), {
      duration: parseFloat(style.getPropertyValue('--dur-spatial')),
      easing: style.getPropertyValue('--ease-spatial'),
    })
    if (!expanded) run.finished.then(() => setClosing(false), () => {})
    return () => run.cancel()
  }, [expanded])
  useEffect(() => {
    if (focused) return
    setExpanded(false)
    setClosing(false)
  }, [focused])
  const toggleWorkspace = () => {
    setClosing(expanded)
    setExpanded(!expanded)
  }
  const [shellOpen, setShellOpen] = useState(false)
  const [shellStarted, setShellStarted] = useState(false)
  const [shellUnseen, setShellUnseen] = useState(false)
  const shellOpenNow = useRef(false)
  shellOpenNow.current = shellOpen
  const toggleShell = () => {
    setShellOpen(!shellOpen)
    setShellStarted(true)
    setShellUnseen(false)
  }
  const [cat, setCat] = useState(false)
  const zs = useRef<number[]>([])
  const closeFocus = () => {
    setExpanded(false)
    setPicked(null)
  }
  const toggleActivity = () => {
    if (shellOpen || (exploring && view === 'issues')) return
    if (!activity.open && focused) closeFocus()
    activity.toggle()
  }
  useEffect(() => {
    if (focused && activity.open) activity.toggle()
    // Keyed on the change, so opening Activity over an open panel is left to toggleActivity.
  }, [focused?.number])
  const [projectOpen, setProjectOpen] = useState(false)
  const at = issues.findIndex((i) => i.number === selected)
  const move = (by: number) => {
    const next = issues[Math.min(issues.length - 1, Math.max(0, at + by))]
    if (next) setPicked(next.number)
  }

  useKeys({
    '1': () => setView('issues'),
    '2': () => setView('agents'),
    a: toggleActivity,
    n: () => setAdding(true),
    'Meta+k': () => setAdding(true),
    'Ctrl+`': toggleShell,
    j: () => view === 'issues' && !composing && move(1),
    k: () => view === 'issues' && !composing && move(-1),
    q: () => view === 'issues' && !composing && at >= 0 && selected !== null && !triaging.includes(selected) && queue(selected),
    e: () => focused && toggleWorkspace(),
    z: () => {
      if (view !== 'agents') return
      const now = Date.now()
      zs.current = [...zs.current.filter((t) => now - t < 1200), now]
      if (zs.current.length >= 3) {
        zs.current = []
        setCat((c) => !c)
      }
    },
    Escape: () =>
      projectOpen
        ? setProjectOpen(false)
        : adding
          ? setAdding(false)
          : shellOpen
            ? toggleShell()
            : exploring && view === 'issues'
              ? document.querySelector('[aria-modal=true]') || hideExplore()
              : expanded
              ? toggleWorkspace()
              : focused
                ? closeFocus()
                : activity.open && activity.toggle(),
  })

  const panel = (queueOpen: boolean) => (
    <Running
      runs={runs}
      queue={queued}
      titles={titles}
      partOf={partOf}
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
    <div className="relative h-dvh overflow-clip">
      <div className="stage absolute inset-0 overflow-clip">
        <section aria-label="Agents" className={`layer layer-agents bg-floor ${view === 'agents' ? '' : 'is-away'}`}>
          <Agents
            runs={runs}
            queue={queued}
            titles={titles}
            selected={focused?.number ?? null}
            active={view === 'agents'}
            cat={cat}
            onCat={() => setCat((c) => !c)}
            onSelect={(n) => (n === null ? closeFocus() : setPicked(n))}
            empty={issuesLoaded && runsLoaded && runs.length === 0 && queued.length === 0}
            onOpenIssues={() => setView('issues')}
            menuOpen={projectOpen}
            panel={panel(false)}
          />
        </section>
        <section aria-label="Issues" className={`layer layer-issues overflow-auto bg-background [container-type:size] ${view === 'issues' ? '' : 'is-away'}`}>
          <div className="flex min-h-full flex-wrap items-stretch">
            <Issues
              issues={issues}
              runs={runs}
              selected={selected}
              onSelect={setPicked}
              onQueue={queue}
              onYolo={yolo}
              onUnqueue={unqueue}
              triaging={triaging}
              onTriage={triage}
              onOpenAgents={() => setView('agents')}
              onExplore={explore}
              onBegin={() => beginExplore()}
              onEdit={(n, fields) => act(`issues/${n}`, 'POST', fields)}
              onComment={(n, body) => act(`issues/${n}/comments`, 'POST', { body })}
              onAnswer={answer}
              onRemove={(n) => act(`issues/${n}`, 'DELETE')}
              onCreate={createAndSelect}
              composing={composing}
              onCompose={setComposing}
              exploring={exploring !== null}
            />
            {/* 1020px is the issue's 740px plus this aside's 280px basis. */}
            <aside
              aria-label="Running and queue"
              className="box-border flex min-w-0 max-w-[340px] flex-[1_1_280px] flex-col gap-2 border-l border-input bg-muted px-3 pb-4 pt-4 @min-[1020px]:sticky @min-[1020px]:top-0 @min-[1020px]:h-[100cqh] @min-[1020px]:self-start @min-[1020px]:overflow-auto"
            >
              {panel(true)}
              <Exploring sessions={sessions} onOpen={openSession} />
            </aside>
          </div>
        </section>
      </div>
      {exploring !== null && (
        <Dialog hidden={view !== 'issues'} onClose={hideExplore}>
          <Explore
            key={exploring.id}
            route={exploring.route}
            title={exploring.number === null ? undefined : titles.get(exploring.number)}
            url={issues.find((i) => i.number === exploring.number)?.url}
            onSend={(text) => act(`${exploring.route}/messages`, 'POST', { text })}
            onHide={hideExplore}
            onClose={() => closeExplore(exploring.route)}
            onParent={parentFound}
          />
        </Dialog>
      )}
      {focused && (
        <>
          <Scrim onClose={expanded ? toggleWorkspace : undefined} className={`t-spatial transition-opacity ${expanded ? '' : 'pointer-events-none opacity-0'}`} />
          <div ref={growRef} className={`pointer-events-none absolute inset-0 ${expanded || closing ? 'z-50' : 'z-[15]'}`}>
            {(expanded || closing) && (
              <div className="absolute inset-0 flex items-center justify-center p-16">
                <div ref={boxRef} inert={!expanded} className={dialogBox}>
                  <Workspace key={focused.number} run={focused} issue={focusedIssue} version={activity.events[0]?.at ?? 0} onCollapse={toggleWorkspace} onClose={closeFocus} onDecide={decide(focused.number)} onResume={() => resume(focused.number)} />
                </div>
              </div>
            )}
            <div
              ref={panelRef}
              inert={expanded}
              className={`t-spatial pointer-events-auto absolute right-4 top-4 flex max-h-[calc(100%-32px)] max-w-[calc(100%-32px)] overflow-hidden rounded-lg border border-input bg-card shadow-[var(--shadow-lg)] transition-opacity ${expanded ? 'opacity-0' : 'opacity-100'}`}
            >
              <AgentPanel
                key={focused.number}
                run={focused}
                issue={focusedIssue}
                onExpand={toggleWorkspace}
                onClose={closeFocus}
                onDecide={decide(focused.number)}
                onResume={() => resume(focused.number)}
              />
            </div>
          </div>
        </>
      )}
      {shellStarted && (
        <Dialog hidden={!shellOpen} onClose={toggleShell}>
          <section
            role="dialog"
            aria-label="Terminal"
            onKeyDownCapture={(e) => {
              if (e.key !== 'Escape') return
              e.preventDefault()
              e.stopPropagation()
              toggleShell()
            }}
            className="flex h-full flex-col"
          >
            <div className="flex min-h-10 items-center justify-between border-b border-border py-1 pl-4 pr-1.5">
              <h2 className="m-0 text-sm font-semibold">Terminal</h2>
              <button type="button" onClick={toggleShell} aria-label="Close" title="Close (Ctrl+`)" className={tool}>
                <X strokeWidth={2} />
              </button>
            </div>
            <Terminal route="shell" active={shellOpen} onOutput={() => !shellOpenNow.current && setShellUnseen(true)} />
          </section>
        </Dialog>
      )}
      <Activity events={activity.events} titles={titles} open={activity.open} onClose={toggleActivity} />
      <Views repo={repo} view={view} onView={setView} needsYou={runs.filter(needsYou).length} working={runs.filter(working).length}
        projectOpen={projectOpen}
        onProject={setProjectOpen}
        onAdd={() => setAdding(true)}
        tools={{ dark, onTheme: toggleTheme, activityOpen: activity.open, unseen: activity.unseen, onActivity: toggleActivity, shellOpen, shellUnseen, onShell: toggleShell }}
      />
      {adding && <CommandBar onClose={() => setAdding(false)} issues={issues} reload={reload} track={track} onExplore={beginExplore} />}
      {error && (
        <p role="alert" className="absolute left-1/2 top-4 z-[60] m-0 max-w-[calc(100%-32px)] -translate-x-1/2 rounded-md border border-input bg-card px-3 py-1.5 text-[13px] shadow-[var(--shadow-sm)]">
          {error}
        </p>
      )}
    </div>
  )
}
