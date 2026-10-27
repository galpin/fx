import { expect, test } from 'vitest'
import { CAT_AT, step, sync, type S } from '@/components/Floor'
import { issue as sample, run } from '@/lib/fixtures'
import type { Run } from '@/lib/runs'

const issue = (number: number) => sample(number, { title: `#${number}`, phase: 'queued' })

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
  mouse: null,
  catAt: null,
  band: 1.15,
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

test('two changes that need you in one lane get separate rows ahead of the running ones', () => {
  const s = { ...state(), reduced: true }
  const merge = { lane: 'merge', stop: 'approve' } as Partial<Run>
  sync(s, [run(30, merge), run(31, merge), run(32)], [], new Map(), null, false)
  step(s, 0.016)
  const [a, b, c] = s.swarms
  expect(a.x).toBe(b.x)
  expect(a.z).not.toBe(b.z)
  expect(c.z).toBeGreaterThan(Math.max(a.z, b.z))
})

test('many changes that need you still leave the running ones their own rows on the floor', () => {
  const s = { ...state(), reduced: true }
  const merge = { lane: 'merge', stop: 'approve' } as Partial<Run>
  sync(s, [...[1, 2, 3, 4, 5].map((n) => run(n, merge)), run(6), run(7)], [], new Map(), null, false)
  step(s, 0.016)
  const zs = s.swarms.map((w) => w.z)
  expect(new Set(zs).size).toBe(7)
  expect(Math.max(...zs)).toBeLessThanOrEqual(6)
})

test('running changes make room at the back while the cat sleeps', () => {
  const s = { ...state(), reduced: true, catPreview: true }
  sync(s, [1, 2, 3, 4, 5, 6, 7, 8, 9].map((n) => run(n)), [], new Map(), null, false)
  step(s, 0.016)
  expect(Math.max(...s.swarms.map((w) => w.z))).toBeLessThanOrEqual(CAT_AT.z - 1)
})

test('a failed change stays on the floor, shown as failed and not driven', () => {
  const s = state()
  const failed = run(23, { step: 'failed', lane: null, driven: false })
  sync(s, [failed], [], new Map(), null, false)
  sync(s, [failed], [], new Map(), null, false)
  expect(s.swarms).toHaveLength(1)
  expect(s.swarms[0].status).toBe('working')
  expect(s.swarms[0].working).toBe(false)
  expect(s.swarms[0].note).toBe('failed')
})
