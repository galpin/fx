import type { Issue, Question } from '@/lib/issues'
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
  questions: [],
  ...over,
})

export const runs: Run[] = [
  run(12, { step: 'ask', lane: 'build', stop: 'ask', detail: { question: 'Keep the old flag as an alias?', options: ['Yes, for one release', 'No, remove it'], recommended: 'Yes, for one release' } }),
  run(14, { step: 'merge', lane: 'merge', stop: 'merge', pull: 'https://github.com/galpin/factory/pull/14', detail: 'feat(cli): list closed issues with fx issues --closed' }),
  run(15, { step: 'step', lane: 'build' }),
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
