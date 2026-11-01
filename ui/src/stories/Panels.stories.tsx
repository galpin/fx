import type { StoryDefault } from '@ladle/react'
import { AddBar, AddedList, type Added } from '@/components/AddBar'
import { Breakdown } from '@/components/Breakdown'
import { ExploreChat } from '@/components/ExploreChat'
import { Activity } from '@/components/Activity'
import { AgentPanel } from '@/components/AgentPanel'
import { Changes } from '@/components/Changes'
import { Header } from '@/components/Header'
import { Agents } from '@/components/Agents'
import { Issues } from '@/components/Issues'
import { Markdown } from '@/components/Markdown'
import { Running } from '@/components/Running'
import { Workspace } from '@/components/Workspace'
import parseDiff from 'parse-diff'
import { explore, exploreBusy, exploreDraft, exploreFiled, exploreRefused, issue, parentIssues, queue, questions, runs, titles } from '@/lib/fixtures'

export default { title: 'Views' } satisfies StoryDefault

const nothing = () => {}
const ok = async () => true

const panel = (queueOpen: boolean, live = runs, queued = queue) => (
  <Running runs={live} queue={queued} titles={titles} partOf={new Map([[15, 14]])} limit={2} running={live.length ? 1 : 0} selected={15} queueOpen={queueOpen} onSelect={nothing} onLimit={nothing} onResume={nothing} />
)

const header = (shellUnseen: boolean, shellOpen = false, repo = 'galpin/factory') => (
  <Header repo={repo} view="issues" onView={nothing} needsYou={2} dark={false} onTheme={nothing} activityOpen={false} unseen={3} onActivity={nothing} onAdd={nothing} shellOpen={shellOpen} shellUnseen={shellUnseen} onShell={nothing} />
)

export const HeaderBar = () => header(false)

export const HeaderTerminalOutput = () => header(true)

export const HeaderTerminalOpen = () => header(false, true)

export const HeaderOtherHost = () => header(false, false, 'git.example.com/acme/widgets')

const diff = `diff --git a/src/cost.rs b/src/cost.rs
index 1111111..2222222 100644
--- a/src/cost.rs
+++ b/src/cost.rs
@@ -10,3 +10,5 @@ pub fn record(issue: u64, usd: f64) -> Result<()> {
     let ledger = Ledger::open()?;
-    ledger.add(issue, usd)
+    let estimate = ledger.estimate(issue)?;
+    ledger.add(issue, usd)?;
+    ledger.compare(issue, estimate, usd)
 }
diff --git a/docs/costs.md b/docs/costs.md
new file mode 100644
--- /dev/null
+++ b/docs/costs.md
@@ -0,0 +1,2 @@
+# Costs
+fx records an estimate with each proposal.
diff --git a/ui/src/lib/cost.ts b/ui/src/lib/cost.ts
index 3333333..4444444 100644
--- a/ui/src/lib/cost.ts
+++ b/ui/src/lib/cost.ts
@@ -1,6 +1,9 @@
 import { api } from './api'
-/* Dollars per issue. */
-export const total = (xs: number[]) => xs.reduce((a, b) => a + b, 0)
+/* Dollars per issue,
+   summed across attempts
+   and rounded to cents. */
+export const total = (xs: number[]): number => Math.round(xs.reduce((a, b) => a + b, 0) * 100) / 100
+export const label = (usd: number) => "$" + usd.toFixed(2)
 export const none = null
diff --git a/notes.xyz b/notes.xyz
index 5555555..6666666 100644
--- a/notes.xyz
+++ b/notes.xyz
@@ -1,2 +1,2 @@
 fn plain() { "not highlighted" }
-// old note
+// new note
`

const manyFiles = Array.from(
  { length: 14 },
  (_, i) => `diff --git a/src/part${i}.rs b/src/part${i}.rs\n--- a/src/part${i}.rs\n+++ b/src/part${i}.rs\n@@ -1 +1 @@\n-old\n+new\n`,
).join('')

const longFile = `diff --git a/src/ledger.rs b/src/ledger.rs
new file mode 100644
--- /dev/null
+++ b/src/ledger.rs
@@ -0,0 +1,120 @@
${Array.from({ length: 120 }, (_, i) => `+let line_${i} = ${i};`).join('\n')}
`

const changesTab = (width: string) => (
  <div className={`flex h-[480px] flex-col overflow-auto rounded-lg border border-input bg-card ${width}`}>
    <Changes files={parseDiff(diff + manyFiles + longFile)} recent="src/ledger.rs" />
  </div>
)

export const ChangesTab = () => changesTab('w-full')

export const ChangesTabNarrow = () => changesTab('w-[360px]')

export const RunningAndQueue = () => <div className="flex w-[320px] flex-col gap-2 rounded-lg border border-input bg-muted px-3 py-4">{panel(true)}</div>

export const AgentPanelAtEachStop = () => (
  <div className="flex flex-wrap items-start gap-4">
    {runs.map((r) => (
      <div key={r.number} className="overflow-hidden rounded-lg border border-input bg-card shadow-[var(--shadow-lg)]">
        <AgentPanel run={r} issue={issue(r.number, { title: titles.get(r.number) })} onExpand={nothing} onClose={nothing} onDecide={async () => {}} onResume={nothing} />
      </div>
    ))}
  </div>
)

const body = `## Summary

The person can leave comments on a change's pull request. fx then has the agents address each comment, or dismiss it with a reason.

## Done when

- [x] Comments reach the agents as feedback.
- [ ] Each reply links the commit that addressed it.

\`\`\`sh
fx go 30
\`\`\`
`

export const IssueReader = () => (
  <div className="flex h-[720px] overflow-auto rounded-lg border border-input [container-type:size]">
    <Issues
      issues={[issue(30, { title: titles.get(30), body, labels: [{ name: 'enhancement' }, { name: 'fx: needs info' }] }), issue(31, { title: titles.get(31) }), ...runs.map((r) => issue(r.number, { title: titles.get(r.number), live: true }))]}
      runs={runs}
      selected={30}
      onSelect={nothing}
      onQueue={nothing}
      onUnqueue={nothing}
      triaging={[]}
      onTriage={nothing}
      onOpenAgents={nothing} onExplore={nothing} onBegin={nothing}
      onEdit={ok}
      onComment={ok}
      onAnswer={ok}
      onRemove={ok}
      onCreate={ok}
      composing={false}
      onCompose={nothing}
    />
  </div>
)

export const IssueBacklogParent = () => (
  <div className="flex h-[720px] overflow-auto rounded-lg border border-input [container-type:size]">
    <Issues
      issues={parentIssues}
      runs={[]}
      selected={144}
      onSelect={nothing}
      onQueue={nothing}
      onUnqueue={nothing}
      triaging={[]}
      onTriage={nothing}
      onOpenAgents={nothing} onExplore={nothing} onBegin={nothing}
      onEdit={ok}
      onComment={ok}
      onAnswer={ok}
      onRemove={ok}
      onCreate={ok}
      composing={false}
      onCompose={nothing}
    />
  </div>
)

export const IssueReaderParent = () => (
  <div className="flex h-[720px] overflow-auto rounded-lg border border-input [container-type:size]">
    <Issues
      issues={parentIssues}
      runs={[]}
      selected={140}
      onSelect={nothing}
      onQueue={nothing}
      onUnqueue={nothing}
      triaging={[]}
      onTriage={nothing}
      onOpenAgents={nothing} onExplore={nothing} onBegin={nothing}
      onEdit={ok}
      onComment={ok}
      onAnswer={ok}
      onRemove={ok}
      onCreate={ok}
      composing={false}
      onCompose={nothing}
    />
  </div>
)

export const IssueReaderNeedsInfo = () => (
  <div className="flex h-[720px] overflow-auto rounded-lg border border-input [container-type:size]">
    <Issues
      issues={[issue(30, { title: titles.get(30), body, phase: 'needs info', labels: [{ name: 'enhancement' }, { name: 'fx: needs info' }], questions }), issue(31, { title: titles.get(31) })]}
      runs={[]}
      selected={30}
      onSelect={nothing}
      onQueue={nothing}
      onUnqueue={nothing}
      triaging={[]}
      onTriage={nothing}
      onOpenAgents={nothing} onExplore={nothing} onBegin={nothing}
      onEdit={ok}
      onComment={ok}
      onAnswer={ok}
      onRemove={ok}
      onCreate={ok}
      composing={false}
      onCompose={nothing}
    />
  </div>
)

export const IssueReaderTriaging = () => (
  <div className="flex h-[720px] overflow-auto rounded-lg border border-input [container-type:size]">
    <Issues
      issues={[issue(30, { title: titles.get(30), body, labels: [{ name: 'enhancement' }, { name: 'fx: needs info' }] }), issue(31, { title: titles.get(31) }), ...runs.map((r) => issue(r.number, { title: titles.get(r.number), live: true }))]}
      runs={runs}
      selected={31}
      onSelect={nothing}
      onQueue={nothing}
      onUnqueue={nothing}
      triaging={[31]}
      onTriage={nothing}
      onOpenAgents={nothing} onExplore={nothing} onBegin={nothing}
      onEdit={ok}
      onComment={ok}
      onAnswer={ok}
      onRemove={ok}
      onCreate={ok}
      composing={false}
      onCompose={nothing}
    />
  </div>
)

export const IssueComposer = () => (
  <div className="flex h-[720px] overflow-auto rounded-lg border border-input [container-type:size]">
    <Issues
      issues={[issue(30, { title: titles.get(30), body }), issue(31, { title: titles.get(31) })]}
      runs={[]}
      selected={30}
      onSelect={nothing}
      onQueue={nothing}
      onUnqueue={nothing}
      triaging={[]}
      onTriage={nothing}
      onOpenAgents={nothing} onExplore={nothing} onBegin={nothing}
      onEdit={ok}
      onComment={ok}
      onAnswer={ok}
      onRemove={ok}
      onCreate={ok}
      composing
      onCompose={nothing}
    />
  </div>
)

const fails = async () => false

export const IssueComposerCreateFails = () => (
  <div className="flex h-[720px] overflow-auto rounded-lg border border-input [container-type:size]">
    <Issues
      issues={[issue(30, { title: titles.get(30), body }), issue(31, { title: titles.get(31) })]}
      runs={[]}
      selected={30}
      onSelect={nothing}
      onQueue={nothing}
      onUnqueue={nothing}
      triaging={[]}
      onTriage={nothing}
      onOpenAgents={nothing} onExplore={nothing} onBegin={nothing}
      onEdit={ok}
      onComment={ok}
      onAnswer={ok}
      onRemove={ok}
      onCreate={fails}
      composing
      onCompose={nothing}
    />
  </div>
)

export const AgentsView = () => (
  <div className="relative h-[620px] overflow-hidden rounded-lg border border-input bg-floor">
    <Agents runs={runs} queue={queue} titles={titles} selected={null} active cat={false} onCat={nothing} onSelect={nothing} empty={false} onOpenIssues={nothing} panel={panel(false)} />
  </div>
)

export const EmptyAgentsView = () => (
  <div className="relative h-[480px] overflow-hidden rounded-lg border border-input bg-floor">
    <Agents runs={[]} queue={[]} titles={titles} selected={null} active cat={false} onCat={nothing} onSelect={nothing} empty onOpenIssues={nothing} panel={panel(false, [], [])} />
  </div>
)

const at = Date.now()
export const ActivityPane = () => (
  <div className="relative flex h-[480px] w-[360px] overflow-hidden rounded-lg border border-input">
    <Activity
      open
      titles={titles}
      onClose={nothing}
      events={[
        { at, issue: 14, type: 'messaged' },
        { at: at - 30_000, issue: 23, type: 'failed', reason: 'cargo test failed twice' },
        { at: at - 60_000, issue: 12, type: 'led', call: { tool: 'ask_you', question: { question: 'Keep the old flag as an alias?' } } },
        { at: at - 120_000, issue: 15, type: 'attempt_ended', stage: 'build', outcome: 'done', summary: 'recorded the estimate on the proposal' },
        { at: at - 300_000, issue: 18, type: 'proposed', summary: 'a chat panel after each stage' },
        { at: at - 600_000, issue: 9, type: 'merged' },
      ]}
    />
  </div>
)

export const MarkdownSample = () => (
  <div className="max-w-[680px]">
    <Markdown text={body} className="text-sm leading-[1.6]" />
  </div>
)

export const WorkspaceAtAQuestion = () => {
  const r = { ...runs.find((x) => x.stop === 'ask')!, driven: false }
  return (
    <div className="h-[640px] w-[1080px] overflow-hidden rounded-lg border border-input bg-card shadow-[var(--shadow-lg)]">
      <Workspace run={r} issue={issue(r.number, { title: titles.get(r.number) })} version={0} onCollapse={nothing} onClose={nothing} onDecide={nothing} onResume={nothing} />
    </div>
  )
}

const added: Added[] = [
  { id: 3, title: 'copy branch name button in the workspace header', number: null, state: 'triaging', error: '' },
  { id: 2, title: 'dark mode flickers', number: 31, state: 'done', error: '' },
  { id: 1, title: 'retry the push', number: 30, state: 'failed', error: 'the triager stopped; run fx triage 30' },
]
const filed = [
  issue(31, { title: 'The page flashes light before dark mode applies', labels: [{ name: 'bug' }, { name: 'fx: ready' }] }),
]

export const AddBarEmpty = () => (
  <div className="relative h-[200px] w-[760px]">
    <AddBar issues={[]} mode="add" reload={async () => {}} onClose={nothing} onExplore={nothing} />
  </div>
)

export const AddBarAdded = () => (
  <div className="w-[640px] overflow-hidden rounded-lg border border-input bg-card shadow-[var(--shadow-lg)]">
    <AddedList added={added} issues={filed} />
  </div>
)

const chat = (state: typeof explore) => (
  <div className="flex h-[560px] w-[900px] overflow-hidden rounded-lg border border-input bg-card shadow-[var(--shadow-lg)]">
    <ExploreChat explore={state} onSend={async () => true} />
    <Breakdown explore={state} />
  </div>
)

export const ExploreChatIdle = () => chat(explore)

export const ExploreChatBusy = () => chat(exploreBusy)

export const ExploreChatRefused = () => chat(exploreRefused)

export const ExploreChatFiled = () => chat(exploreFiled)

export const ExploreChatDraft = () => chat(exploreDraft)

export const BreakdownPanel = () => (
  <div className="flex h-[480px] w-[360px] overflow-hidden rounded-lg border border-input bg-card">
    <Breakdown explore={explore} />
  </div>
)
