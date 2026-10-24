import { expect, test } from 'vitest'
import { drawCat, type CatState } from '@/components/Cat'

test('the cat forms only when summoned, sleeps, and leaves when dismissed', () => {
  const ctx = new Proxy({}, { get: () => () => {}, set: () => true }) as CanvasRenderingContext2D
  const s: CatState = { cat: null, catPreview: false, mouse: null, catAt: null, t: 0, reduced: true }
  const P = () => ({ x: 0, y: 0, s: 1 })
  const cfg = { rainbow: Array.from({ length: 7 }, () => [1, 2, 3] as [number, number, number]), pink: [4, 5, 6] as [number, number, number], sub: [7, 8, 9] as [number, number, number] }
  const step = (times: number) => {
    for (let i = 0; i < times; i++) {
      s.t += 0.1
      drawCat(ctx, s, P, cfg, 800, 600, 0.1)
    }
  }
  step(30)
  expect(s.cat).toBeNull()
  s.catPreview = true
  step(20)
  expect(s.cat?.state).toBe('sleeping')
  s.catPreview = false
  step(1)
  expect(s.cat?.state).toBe('leaving')
  step(10)
  expect(s.cat).toBeNull()
})
