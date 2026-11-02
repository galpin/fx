// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, expect, it, vi } from 'vitest'
import { Issues } from '@/components/Issues'
import { issue, parentIssues, questions } from '@/lib/fixtures'

afterEach(cleanup)

Element.prototype.scrollIntoView = () => {}

const nothing = () => {}
const ok = async () => true

const show = (item: ReturnType<typeof issue>, onRemove = ok, triaging: number[] = [], all = [item], onExplore = nothing, onBegin = nothing) =>
  render(
    <Issues
      issues={all}
      runs={[]}
      selected={item.number}
      onSelect={nothing}
      onQueue={nothing}
      onUnqueue={nothing}
      triaging={triaging}
      onTriage={nothing}
      onOpenAgents={nothing}
      onExplore={onExplore}
      onBegin={onBegin}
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

it('separates the comment form from Close with a rule, shown only when Close is', () => {
  show(issue(7))
  expect(screen.getByRole('separator')).toBeTruthy()
  cleanup()
  show(issue(7, { live: true }))
  expect(screen.queryByRole('separator')).toBeNull()
})

it('lists a parent and its sub-issues flat, marking the sub-issue', () => {
  show(parentIssues[0], ok, [], parentIssues)
  const backlog = screen.getByRole('navigation', { name: 'Backlog' })
  expect(backlog.querySelectorAll(':scope > ol > li')).toHaveLength(3)
  expect(within(backlog).getByText(/· 1\/5/)).toBeTruthy()
  expect(within(backlog).getByText(/· part of #140/)).toBeTruthy()
})

it('starts an exploration from the Explore button beside New issue', () => {
  const onBegin = vi.fn()
  show(parentIssues[0], ok, [], parentIssues, nothing, onBegin)
  const backlog = screen.getByRole('navigation', { name: 'Backlog' })
  fireEvent.click(within(backlog).getByRole('button', { name: 'Explore' }))
  expect(onBegin).toHaveBeenCalled()
})

it('shows a parent with its status and cost and an Explore button', () => {
  const onExplore = vi.fn()
  show(parentIssues[0], ok, [], parentIssues, onExplore)
  const reader = screen.getByRole('article', { name: 'Issue' })
  expect(within(reader).getByText('parent')).toBeTruthy()
  expect(reader.textContent).toContain('1 merged · 1 running · 1 queued · 2 later · $2.14 so far')
  const explore = within(reader).getByRole('button', { name: 'Explore' }) as HTMLButtonElement
  expect(explore.disabled).toBe(false)
  fireEvent.click(explore)
  expect(onExplore).toHaveBeenCalledWith(140)
  expect(within(reader).queryByRole('button', { name: 'Queue' })).toBeNull()
})

it('links the issue number in the reader to GitHub in a new tab', () => {
  show(issue(7))
  const reader = screen.getByRole('article', { name: 'Issue' })
  const link = within(reader).getByRole('link', { name: '#7' })
  expect(link.getAttribute('href')).toBe('https://github.com/galpin/factory/issues/7')
  expect(link.getAttribute('target')).toBe('_blank')
})
