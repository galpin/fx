// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, expect, it, vi } from 'vitest'
import { Issues } from '@/components/Issues'
import { issue, questions } from '@/lib/fixtures'

afterEach(cleanup)

Element.prototype.scrollIntoView = () => {}

const nothing = () => {}
const ok = async () => true

const show = (item: ReturnType<typeof issue>, onRemove = ok, triaging: number[] = []) =>
  render(
    <Issues
      issues={[item]}
      runs={[]}
      selected={item.number}
      onSelect={nothing}
      onQueue={nothing}
      onUnqueue={nothing}
      triaging={triaging}
      onTriage={nothing}
      onOpenAgents={nothing}
      onEdit={ok}
      onComment={ok}
      onAnswer={ok}
      onRemove={onRemove}
      onCreate={ok}
      composing={false}
      onCompose={nothing}
    />,
  )

it('asks before closing, then closes the issue', () => {
  const onRemove = vi.fn(ok)
  show(issue(7), onRemove)
  fireEvent.click(screen.getByRole('button', { name: 'Close' }))
  expect(onRemove).not.toHaveBeenCalled()
  const dialog = screen.getByRole('dialog', { name: 'Close this issue?' })
  expect(dialog.textContent).toContain('closes on GitHub as not planned')
  fireEvent.click(within(dialog).getByRole('button', { name: 'Close' }))
  expect(onRemove).toHaveBeenCalledWith(7)
})

it('leaves the issue open on Cancel and on Esc', () => {
  const onRemove = vi.fn(ok)
  show(issue(7), onRemove)
  fireEvent.click(screen.getByRole('button', { name: 'Close' }))
  fireEvent.click(screen.getByRole('button', { name: 'Cancel' }))
  expect(screen.queryByRole('dialog')).toBeNull()
  fireEvent.click(screen.getByRole('button', { name: 'Close' }))
  fireEvent.keyDown(document, { key: 'Escape' })
  expect(screen.queryByRole('dialog')).toBeNull()
  expect(onRemove).not.toHaveBeenCalled()
})

it('keeps Tab inside the dialog', () => {
  show(issue(7))
  fireEvent.click(screen.getByRole('button', { name: 'Close' }))
  const dialog = screen.getByRole('dialog')
  const [cancel, close] = within(dialog).getAllByRole('button')
  close.focus()
  fireEvent.keyDown(document, { key: 'Tab' })
  expect(document.activeElement).toBe(cancel)
  fireEvent.keyDown(document, { key: 'Tab', shiftKey: true })
  expect(document.activeElement).toBe(close)
})

it('shows the question form for a needs-info issue', () => {
  show(issue(7, { questions }))
  expect(screen.getByRole('region', { name: 'Questions' })).toBeTruthy()
})

it('hides the question form while the issue is triaging', () => {
  show(issue(7, { questions }), ok, [7])
  expect(screen.queryByRole('region', { name: 'Questions' })).toBeNull()
})

it('offers no Close on an issue with a live change, and no Remove in the header', () => {
  show(issue(7, { live: true }))
  expect(screen.queryByRole('button', { name: 'Close' })).toBeNull()
  expect(screen.queryByRole('button', { name: 'Remove' })).toBeNull()
})
