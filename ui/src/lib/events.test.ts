import { expect, test } from 'vitest'
import { describe } from './events'

test('a triaged event shows its verdict', () => {
  expect(describe({ at: 1, issue: 1, type: 'triaged', verdict: { state: 'needs_info' } }).text).toBe('triaged: needs info')
})

test('a started event says when the change is yolo', () => {
  expect(describe({ at: 1, issue: 1, type: 'started', yolo: false }).text).toBe('started')
  expect(describe({ at: 1, issue: 1, type: 'started', yolo: true }).text).toBe('started (yolo)')
})
