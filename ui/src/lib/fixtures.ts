import type { Explore, Message, Summary } from '@/lib/explore'
import type { Issue, Parent, Question } from '@/lib/issues'
import type { Run } from '@/lib/runs'

export const run = (number: number, over: Partial<Run> = {}): Run => ({
  number,
  branch: `fx/${number}`,
  proposal: null,
  summary: '',
  pull: null,
  step: 'propose',
  lane: 'propose',
  stop: null,
  detail: null,
  driven: true,
  yolo: false,
  decision: null,
  attempts: [],
  usd: 0,
  ...over,
})

export const issue = (number: number, over: Partial<Issue> = {}): Issue => ({
  number,
  title: `Issue ${number}`,
  url: `https://github.com/galpin/factory/issues/${number}`,
  body: '',
  author: { login: 'galpin' },
  createdAt: new Date(Date.now() - 2 * 86_400_000).toISOString(),
  comments: [],
  labels: [],
  standing: 'rest',
  phase: null,
  live: false,
  yolo: false,
  decision: null,
  questions: [],
  ...over,
})

export const runs: Run[] = [
  run(12, { step: 'ask', lane: 'build', stop: 'ask', detail: { question: 'Keep the old flag as an alias?', options: ['Yes, for one release', 'No, remove it'], recommended: 'Yes, for one release' } }),
  run(14, { step: 'merge', lane: 'merge', stop: 'merge', pull: 'https://github.com/galpin/factory/pull/14', detail: 'feat(cli): list closed issues with fx issues --closed' }),
  run(15, { step: 'step', lane: 'build', yolo: true, decision: { spec: 'no', spec_reason: 'Copy only.', human: 'merge', human_reason: 'It touches package.json.', floors: ['ui/package.json'] } }),
  run(18, { step: 'approve', lane: 'propose', stop: 'approve' }),
  run(21, { step: 'checks', lane: 'check', driven: false }),
  run(23, { step: 'failed', lane: null, driven: false, detail: 'cargo test failed twice: tests/ui.rs serves_the_page' }),
]

export const titles = new Map<number, string>([
  [12, 'Rename the config flag'],
  [14, 'List closed issues'],
  [15, 'Record cost estimates'],
  [18, 'Chat to an agent after a stage'],
  [21, 'Syntax highlighting in the diff'],
  [23, 'Serve the page from the binary'],
  [30, 'Support resolving comments on a PR'],
  [31, 'Elicitation when triage has questions'],
])

export const queue: Issue[] = [issue(30, { title: titles.get(30), phase: 'queued' }), issue(31, { title: titles.get(31), phase: 'queued' })]

export const questions: Question[] = [
  { question: 'Which store should hold the answers?', options: ['SQLite', 'A JSON file', 'GitHub comments'], recommended: 'GitHub comments' },
  { question: 'What should happen to the old data?', options: [], recommended: null },
]

export const parent: Parent = {
  subIssues: [
    { number: 141, title: 'Nest sub-issues under their parent', state: 'merged', phase: 'merged' },
    { number: 142, title: "Show a parent's progress", state: 'running', phase: 'building' },
    { number: 143, title: 'Talk an issue through with the explorer', state: 'queued', phase: 'queued' },
  ],
  later: [
    { title: 'Explore a parent again', note: 'once the first three merge' },
    { title: 'Name the parent on running rows', note: null },
  ],
  outline: {
    outcome: 'Big features are planned in a chat with the explorer, then built as sub-issues.',
    decided: ['Sub-issues are GitHub sub-issues', 'A parent has no stored status'],
  },
  status: '3 issues · 1 merged · 1 running · 1 queued · 2 later',
  usd: 2.14,
}

export const parentIssues: Issue[] = [
  issue(140, { title: 'Plan big features with the explorer', phase: 'parent', labels: [{ name: 'enhancement' }, { name: 'fx: parent' }], parent }),
  issue(142, { title: parent.subIssues[1].title, partOf: 140, live: true, phase: 'building' }),
  issue(143, { title: parent.subIssues[2].title, partOf: 140, phase: 'queued' }),
  issue(144, { title: 'Explore a parent again', partOf: 140 }),
  issue(139, { title: 'Show cost per stage' }),
]

const exploreMessages: Message[] = [
  { from: 'you', text: 'A big feature should become sub-issues as we go. Start with the nesting.' },
  {
    from: 'explorer',
    text: 'I read `issues.rs` and `Issues.tsx`. Three pieces stand out.',
    actions: [
      { tool: 'add_issue', id: 'd1', title: 'Nest sub-issues under their parent' },
      { tool: 'add_issue', id: 'd2', title: "Show a parent's progress" },
      { tool: 'add_issue', id: 'd3', title: 'Show the parent on the floor' },
    ],
  },
  { from: 'you', text: 'Drop the floor one, and add a chat first.' },
  {
    from: 'explorer',
    text: 'Done. Should closing #140 close its sub-issues?',
    actions: [
      { tool: 'remove_issue', id: 'd3' },
      { tool: 'add_issue', id: 'd4', title: 'Talk an issue through in a chat' },
      { tool: 'move_issue', id: 'd4', position: 0 },
    ],
  },
]

export const explore: Explore = {
  key: null,
  number: 140,
  title: 'Plan big features with the explorer',
  busy: false,
  activity: null,
  model: 'claude/sonnet',
  usd: 0.52,
  messages: exploreMessages,
  outline: parent.outline,
  next: [
    { id: 'd4', title: 'Talk an issue through in a chat', summary: '', note: 'Just added' },
    { id: 'd1', title: 'Nest sub-issues under their parent', summary: '', note: 'Can run beside 1' },
    { id: 'd2', title: "Show a parent's progress", summary: '', note: 'After 2' },
  ],
  later: [
    { id: 'l1', title: 'Explore a parent again', note: null },
    { id: 'l2', title: 'Name the parent on running rows', note: null },
  ],
  filed: [{ id: `#${parent.subIssues[0].number}`, number: parent.subIssues[0].number, title: 'Mark an issue as a parent', state: 'merged', readOnly: true, edited: false, removed: false }],
}

export const exploreDraft: Explore = {
  ...explore,
  key: 'd1',
  number: null,
  title: '',
  usd: 0.12,
  messages: [
    { from: 'you', text: 'Work offline' },
    {
      from: 'explorer',
      text: 'Offline means queueing writes to GitHub until it is back. Two pieces, I think.',
      actions: [
        { tool: 'add_issue', id: 'd1', title: 'Queue GitHub writes while offline' },
        { tool: 'add_issue', id: 'd2', title: 'Replay the queue when GitHub is back' },
      ],
    },
  ],
  next: [
    { id: 'd1', title: 'Queue GitHub writes while offline', summary: '', note: null },
    { id: 'd2', title: 'Replay the queue when GitHub is back', summary: '', note: 'After 1' },
  ],
  later: [],
  filed: [],
}

export const exploreBusy: Explore = { ...explore, busy: true, activity: 'Reading drive.rs' }

export const exploreRefused: Explore = {
  ...explore,
  messages: [
    ...exploreMessages,
    { from: 'you', text: 'Rename the first one.' },
    { from: 'explorer', text: 'I could not do that one.', actions: [], refused: [`#${parent.subIssues[0].number} is merged`] },
  ],
}

export const exploreFiled: Explore = {
  ...explore,
  next: [],
  messages: [...exploreMessages, { from: 'factory', text: 'd1 is now #151.\n#150 is edited.\n#152 is closed as not planned.\n#151 is triaged.' }],
  filed: [
    ...explore.filed,
    { id: `#${150}`, number: 150, title: 'Reopen Explore on a parent', state: 'waiting', readOnly: false, edited: true, removed: false },
    { id: `#${152}`, number: 152, title: 'Count sub-issues in the header', state: 'waiting', readOnly: false, edited: false, removed: true },
  ],
}

export const sessions: Summary[] = [
  { key: `#${140}`, number: 140, title: 'Plan big features', busy: true, drafts: 3, usd: 0.52 },
  { key: 'd2', number: null, title: '', busy: false, drafts: 0, usd: 0.08 },
]
