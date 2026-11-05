import { expect, test } from 'vitest'
import { at, beat, particles, pulse, rest } from '@/components/Comet'

test('the beat is 4.8s', () => {
  expect(beat()).toBe(4800)
})

test('the calm pulse has a 2.2s period, independent of the beat', () => {
  expect(pulse(0)).toBeCloseTo(1)
  expect(pulse(1100)).toBeCloseTo(0.45)
  expect(pulse(2200)).toBeCloseTo(1)
  expect(pulse(4800)).toBeCloseTo(pulse(4800 - 2 * 2200))
})

test('particles are on the ring at the start, gathered from 45% to 62%, and back on the ring at the end', () => {
  const start = at(0, 'working').radius
  expect(start).toBeCloseTo(5)
  expect(at(0.45, 'working').radius).toBeLessThan(2)
  expect(at(0.62, 'working').radius).toBe(at(0.45, 'working').radius)
  expect(at(0.53, 'working').radius).toBe(at(0.45, 'working').radius)
  expect(at(1, 'working').radius).toBeCloseTo(5)
})

test('needs-you particles use a lane at 0.75 of the radius', () => {
  expect(at(0, 'needs').radius).toBeCloseTo(5 * 0.75)
})

test('there are at least 3 particles, repeating the kinds with needs-you first', () => {
  expect(particles(0, 0)).toEqual([])
  expect(particles(1, 0)).toEqual(['working', 'working', 'working'])
  expect(particles(1, 1)).toEqual(['needs', 'working', 'needs'])
  expect(particles(3, 2)).toEqual(['needs', 'needs', 'working', 'working', 'working'])
})

test('resting needs-you particles sit on the lane, evenly spaced and the first at the top', () => {
  expect(rest(0, 3).radius).toBeCloseTo(5 * 0.75)
  expect(rest(0, 3).angle).toBeCloseTo(-Math.PI / 2)
  expect(rest(1, 3).angle - rest(0, 3).angle).toBeCloseTo((2 * Math.PI) / 3)
  expect(rest(1, 4).angle).toBeCloseTo(0)
})
