import { describe, expect, it } from 'vitest'
import { needsYou, stateOf, working, type Run } from '@/lib/runs'

const run = (over: Partial<Run>): Run => ({
  number: 1,
  branch: 'fx/1-x',
  proposal: null,
  summary: '',
  pull: null,
  step: 'merge',
  lane: 'merge',
  stop: null,
  detail: null,
  driven: false,
  yolo: false,
  decision: null,
  attempts: [],
  usd: 0,
  ...over,
})

describe('merge states', () => {
  it('needs you, ready for review, when the person has yet to choose merge', () => {
    const r = run({ step: 'merge', stop: 'merge', driven: false })
    expect(needsYou(r)).toBe(true)
    expect(working(r)).toBe(false)
    expect(stateOf(r)).toBe('Ready for review')
  })

  it('needs you, waiting in a terminal, at the Merge? prompt', () => {
    const r = run({ step: 'merge', stop: 'merge', driven: true })
    expect(needsYou(r)).toBe(true)
    expect(working(r)).toBe(false)
    expect(stateOf(r)).toBe('waiting in a terminal')
  })

  it('is working, merging, while a process merges', () => {
    const r = run({ step: 'merging', stop: null, driven: true })
    expect(needsYou(r)).toBe(false)
    expect(working(r)).toBe(true)
    expect(stateOf(r)).toBe('merging')
  })

  it('is stopped when a merge is interrupted', () => {
    const r = run({ step: 'merging', stop: null, driven: false })
    expect(needsYou(r)).toBe(false)
    expect(working(r)).toBe(false)
    expect(stateOf(r)).toBe('Stopped')
  })
})
