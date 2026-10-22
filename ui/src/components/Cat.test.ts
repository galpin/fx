import { expect, test } from 'vitest'
import { drawCat, type CatState } from '@/components/Cat'

test('the cat forms when idle, sleeps, and leaves when work arrives', () => {
  const ctx = new Proxy({}, { get: () => () => {}, set: () => true }) as CanvasRenderingContext2D
  const s: CatState = { cat: null, catPreview: false, idleT: 0, mouse: null, catAt: null, t: 0, reduced: true }
  const P = () => ({ x: 0, y: 0, s: 1 })
  const cfg = { rainbow: Array.from({ length: 7 }, () => [1, 2, 3] as [number, number, number]), pink: [4, 5, 6] as [number, number, number], sub: [7, 8, 9] as [number, number, number] }
  const step = (idle: boolean, times: number) => {
    for (let i = 0; i < times; i++) {
      s.t += 0.1
      drawCat(ctx, s, P, cfg, idle, 800, 600, 0.1)
    }
  }
  step(true, 10)
  expect(s.cat).toBeNull()
  step(true, 20)
  expect(s.cat?.state).toBe('sleeping')
  step(false, 1)
  expect(s.cat?.state).toBe('leaving')
  step(false, 10)
  expect(s.cat).toBeNull()
})
