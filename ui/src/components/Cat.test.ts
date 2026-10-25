import { expect, test } from 'vitest'
import { drawCat, underCat, type CatState } from '@/components/Cat'
import { CAT_AT, DEPTH, HALF } from '@/components/Floor'

const ctx = new Proxy({}, { get: () => () => {}, set: () => true }) as CanvasRenderingContext2D
const P = (x: number, z: number) => ({ x: 400 + x * 50, y: 450 - z * 60, s: 0.8 })
const cfg = { rainbow: Array.from({ length: 7 }, () => [1, 2, 3] as [number, number, number]), pink: [4, 5, 6] as [number, number, number], sub: [7, 8, 9] as [number, number, number] }

test('the cat forms only when summoned, sleeps, and leaves when dismissed', () => {
  const s: CatState = { cat: null, catPreview: false, mouse: null, catAt: null, t: 0, reduced: true }
  const step = (times: number) => {
    for (let i = 0; i < times; i++) {
      s.t += 0.1
      drawCat(ctx, s, P, CAT_AT, cfg, 800, 600, 0.1)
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

test('the cat sleeps in the back right corner, whole and clear of the centre', () => {
  const s: CatState = { cat: null, catPreview: true, mouse: null, catAt: null, t: 0, reduced: true }
  drawCat(ctx, s, P, CAT_AT, cfg, 800, 600, 0.1)
  const at = s.catAt!
  const centre = P(0, DEPTH / 2)
  expect(at).toMatchObject({ x: P(CAT_AT.x, CAT_AT.z).x, y: P(CAT_AT.x, CAT_AT.z).y })
  expect(underCat(s, at.x, at.y)).toBe(true)
  expect(underCat(s, centre.x, centre.y)).toBe(false)
  expect(at.x - 66 * at.sc).toBeGreaterThan(P(0, DEPTH).x)
  expect(at.x + 66 * at.sc).toBeLessThan(P(HALF, 0).x)
  expect(at.y - 76 * at.sc).toBeGreaterThan(0)
})

test('the cat leaves from where it sleeps', () => {
  const s: CatState = { cat: null, catPreview: true, mouse: null, catAt: null, t: 0, reduced: true }
  drawCat(ctx, s, P, CAT_AT, cfg, 800, 600, 0.1)
  s.catPreview = false
  drawCat(ctx, s, P, CAT_AT, cfg, 800, 600, 0.1)
  const at = P(CAT_AT.x, CAT_AT.z)
  for (const p of s.cat!.parts) expect(Math.abs(p.x - at.x)).toBeLessThanOrEqual(15)
})
