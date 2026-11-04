import { expect, test } from 'vitest'
import { at, beat, particles } from '@/components/Comet'

test('the beat is 4.8s while agents work and 2.4s once a change needs you', () => {
  expect(beat(0)).toBe(4800)
  expect(beat(1)).toBe(2400)
})

test('particles are on the ring at the start, gathered from 45% to 62%, and back on the ring at the end', () => {
  const start = at(0, 'working').radius
  expect(start).toBeCloseTo(6.5)
  expect(at(0.45, 'working').radius).toBeLessThan(2)
  expect(at(0.62, 'working').radius).toBe(at(0.45, 'working').radius)
  expect(at(0.53, 'working').radius).toBe(at(0.45, 'working').radius)
  expect(at(1, 'working').radius).toBeCloseTo(6.5)
})

test('needs-you particles use a lane at 0.75 of the radius', () => {
  expect(at(0, 'needs').radius).toBeCloseTo(6.5 * 0.75)
})

test('there are at least 3 particles, repeating the kinds with needs-you first', () => {
  expect(particles(0, 0)).toEqual([])
  expect(particles(1, 0)).toEqual(['working', 'working', 'working'])
  expect(particles(1, 1)).toEqual(['needs', 'working', 'needs'])
  expect(particles(3, 2)).toEqual(['needs', 'needs', 'working', 'working', 'working'])
})
