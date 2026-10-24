import { expect, test } from 'vitest'
import { binding } from './keys'

const press = (key: string, ctrlKey: boolean, textarea: boolean) => ({
  key,
  ctrlKey,
  metaKey: false,
  altKey: false,
  target: { closest: () => (textarea ? {} : null) },
})
const bindings = { 'Ctrl+`': () => {}, a: () => {} }

test('a chord fires with Ctrl held, from a text field too', () => {
  expect(binding(bindings, press('`', true, true))).toBe(bindings['Ctrl+`'])
  expect(binding(bindings, press('`', true, false))).toBe(bindings['Ctrl+`'])
})

test('a chord does not fire without Ctrl, and Ctrl alone does not fire a plain key', () => {
  expect(binding(bindings, press('`', false, false))).toBeUndefined()
  expect(binding(bindings, press('a', true, false))).toBeUndefined()
})

test('a plain key does not fire from a text field', () => {
  expect(binding(bindings, press('a', false, true))).toBeUndefined()
  expect(binding(bindings, press('a', false, false))).toBe(bindings.a)
})
