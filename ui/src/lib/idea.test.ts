import { expect, test } from 'vitest'
import { splitIdea } from './idea'

test('a one-line idea is the title, with no body', () => {
  expect(splitIdea('copy branch name')).toEqual({ title: 'copy branch name', body: '' })
})

test('the rest of several lines is the body', () => {
  expect(splitIdea('title\n\nmore\ndetail\n')).toEqual({ title: 'title', body: 'more\ndetail' })
})

test('a long line is cut at a word and the tail starts the body', () => {
  const line = `${Array(15).fill('word').join(' ')} tail words`
  const { title, body } = splitIdea(line)!
  expect(title.length).toBeLessThanOrEqual(72)
  expect(title.endsWith('word')).toBe(true)
  expect(`${title} ${body}`).toBe(line)
})

test('a long line with no space is cut at the limit', () => {
  expect(splitIdea('x'.repeat(100))).toEqual({ title: 'x'.repeat(72), body: 'x'.repeat(28) })
})

test('a blank idea is refused', () => {
  expect(splitIdea(' \n ')).toBeNull()
})
