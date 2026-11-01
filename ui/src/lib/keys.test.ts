import { expect, test } from 'vitest'
import { binding, handleKey } from './keys'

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

class FakeKeyboardEvent extends Event {
  constructor(
    private readonly init: { key: string; ctrlKey?: boolean; metaKey?: boolean },
    private readonly element: { closest: () => unknown } = { closest: () => null },
  ) {
    super('keydown', { cancelable: true })
  }
  get key() {
    return this.init.key
  }
  get ctrlKey() {
    return this.init.ctrlKey ?? false
  }
  get metaKey() {
    return this.init.metaKey ?? false
  }
  get altKey() {
    return false
  }
  get target() {
    return this.element as unknown as EventTarget
  }
}

test('a real keyboard event, whose fields are prototype getters, fires its binding', () => {
  const calls: string[] = []
  const handlers = { 'Ctrl+`': () => calls.push('drawer'), a: () => calls.push('a') }

  const chord = new FakeKeyboardEvent({ key: '`', ctrlKey: true })
  handleKey(handlers, chord as unknown as KeyboardEvent)
  const plain = new FakeKeyboardEvent({ key: 'a' })
  handleKey(handlers, plain as unknown as KeyboardEvent)

  expect(calls).toEqual(['drawer', 'a'])
  expect(chord.defaultPrevented).toBe(true)
  expect(plain.defaultPrevented).toBe(true)
})

test('an unbound key leaves the event alone', () => {
  const e = new FakeKeyboardEvent({ key: 'z' })
  handleKey(bindings, e as unknown as KeyboardEvent)
  expect(e.defaultPrevented).toBe(false)
})

test('a plain key does not fire from a text field, N included', () => {
  const open = () => {}
  expect(binding({ n: open }, press('n', false, true))).toBeUndefined()
  expect(binding({ n: open }, press('n', false, false))).toBe(open)
})

test('Cmd+K fires its binding, from a text field too, and other Cmd chords are left alone', () => {
  const calls: string[] = []
  const handlers = { 'Meta+k': () => calls.push('bar'), k: () => calls.push('k') }
  const typing = { closest: () => ({}) }
  const e = new FakeKeyboardEvent({ key: 'k', metaKey: true }, typing)
  handleKey(handlers, e as unknown as KeyboardEvent)
  const copy = new FakeKeyboardEvent({ key: 'c', metaKey: true })
  handleKey(handlers, copy as unknown as KeyboardEvent)
  expect(calls).toEqual(['bar'])
  expect(e.defaultPrevented).toBe(true)
  expect(copy.defaultPrevented).toBe(false)
})
