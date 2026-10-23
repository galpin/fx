import { expect, test } from 'vitest'
import { describe } from './events'

test('a triaged event shows its verdict', () => {
  expect(describe({ at: 1, issue: 1, type: 'triaged', verdict: { state: 'needs_info' } }).text).toBe('triaged: needs info')
})
