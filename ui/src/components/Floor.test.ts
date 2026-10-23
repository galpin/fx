import { expect, test } from 'vitest'
import { sync, type S } from '@/components/Floor'
import type { Issue } from '@/lib/issues'
import type { Run } from '@/lib/runs'

const run = (number: number, over: Partial<Run> = {}): Run => ({
  number,
  branch: `fx/${number}`,
  proposal: null,
  summary: '',
  pull: null,
  step: 'shape',
  lane: 'shape',
  stop: null,
  detail: null,
  driven: true,
  worktree: `/tmp/${number}`,
  attempts: [],
  usd: 0,
  ...over,
})

const issue = (number: number) => ({ number, title: `#${number}`, phase: 'queued', live: false }) as Issue

const state = (): S => ({
  swarms: [],
  queue: [],
  queued: [],
  entering: null,
  cam: { tx: 0, tz: 0, pitch: 0, dist: 11, ax: null, ay: null },
  preset: 0,
  t: 0,
  lastT: 0,
  hover: null,
  selected: null,
  colours: null,
  dark: false,
  reduced: false,
  cat: null,
  catPreview: false,
  idleT: 0,
  mouse: null,
  catAt: null,
})

test('a queued issue that starts arrives through the card, once', () => {
  const s = state()
  const titles = new Map([[7, 'Seven']])
  sync(s, [], [issue(7)], titles, null, false)
  sync(s, [run(7)], [], titles, null, false)
  sync(s, [run(7)], [], titles, null, false)
  expect(s.entering?.issue).toEqual({ num: 7, title: 'Seven' })
  expect(s.swarms).toHaveLength(0)
  s.entering = null
  s.swarms.push({ num: 7 } as S['swarms'][number])
  sync(s, [run(7, { stop: 'approve' })], [], titles, null, false)
  expect(s.swarms).toHaveLength(1)
  expect(s.swarms[0].needs).toBe(true)
})

test('a run that was never queued spawns in place and leaves when it is gone', () => {
  const s = state()
  sync(s, [run(3)], [], new Map(), null, false)
  expect(s.swarms.map((w) => [w.num, w.status])).toEqual([[3, 'working']])
  sync(s, [], [], new Map(), null, false)
  expect(s.swarms[0].status).toBe('leaving')
})

test('the queue is remembered until the run shows up', () => {
  const s = state()
  sync(s, [], [issue(9)], new Map(), null, false)
  sync(s, [], [], new Map(), null, false)
  expect(s.queued).toEqual([9])
  sync(s, [run(9)], [], new Map(), null, false)
  expect(s.entering?.issue.num).toBe(9)
})
