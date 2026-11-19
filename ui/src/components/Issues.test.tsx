// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, expect, it, vi } from 'vitest'
import { Issues } from '@/components/Issues'
import { issue, parentIssues, questions, run } from '@/lib/fixtures'
import type { Run } from '@/lib/runs'

afterEach(cleanup)

Element.prototype.scrollIntoView = () => {}

const nothing = () => {}
const ok = async () => true

const show = (item: ReturnType<typeof issue>, onRemove = ok, triaging: number[] = [], all = [item], onExplore = nothing, onBegin = nothing, runList: Run[] = [], onYolo = nothing, onSelect = nothing) =>
  render(
    <Issues
      issues={all}
      runs={runList}
      selected={item.number}
      onSelect={onSelect}
      onQueue={nothing}
      onYolo={onYolo}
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
  expect(backlog.querySelectorAll(':scope > ol > li')).toHaveLength(5)
  expect(within(backlog).getByText(/· 1\/5/)).toBeTruthy()
  expect(within(backlog).getAllByText(/· part of #140/)).toHaveLength(3)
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

it('keeps a queued issue in the backlog, marked with its place in the queue', () => {
  const all = [issue(19), issue(20, { phase: 'queued' }), issue(21, { phase: 'queued' })]
  show(all[0], ok, [], all)
  const backlog = screen.getByRole('navigation', { name: 'Backlog' })
  expect(backlog.querySelectorAll(':scope > ol > li')).toHaveLength(3)
  expect(within(backlog).getByText(/queued 1/).className).toContain('text-muted-foreground')
  expect(within(backlog).getByText(/queued 2/).className).toContain('text-muted-foreground')
})

it('keeps a running issue in the backlog, with the working dot and its stage', () => {
  const all = [issue(15, { live: true, phase: 'building' })]
  show(all[0], ok, [], all, nothing, nothing, [run(15, { step: 'step', lane: 'build' })])
  const backlog = screen.getByRole('navigation', { name: 'Backlog' })
  const stage = within(backlog).getByText('building')
  expect(stage.querySelector('.bg-working')).toBeTruthy()
})

it('marks a running issue that needs you with the signal dot', () => {
  const all = [issue(18, { live: true, phase: 'asking' })]
  show(all[0], ok, [], all, nothing, nothing, [run(18, { step: 'ask', lane: 'build', stop: 'ask' })])
  const backlog = screen.getByRole('navigation', { name: 'Backlog' })
  const stage = within(backlog).getByText('needs you')
  expect(stage.querySelector('.bg-signal')).toBeTruthy()
})

it('counts every open issue in the backlog header', () => {
  const all = [issue(10), issue(11, { phase: 'queued' }), issue(12, { live: true, phase: 'building' }), issue(13)]
  show(all[0], ok, [], all)
  const backlog = screen.getByRole('navigation', { name: 'Backlog' })
  expect(within(backlog).getByText('4 open')).toBeTruthy()
})

it('opens a listed sub-issue from its row in the parent, and leaves a merged one as plain text', () => {
  const onSelect = vi.fn()
  show(parentIssues[0], ok, [], parentIssues, nothing, nothing, [], nothing, onSelect)
  const reader = screen.getByRole('article', { name: 'Issue' })
  fireEvent.click(within(reader).getByRole('button', { name: /#142/ }))
  expect(onSelect).toHaveBeenCalledWith(142)
  expect(within(reader).queryByRole('button', { name: /#141/ })).toBeNull()
  expect(within(reader).getByText('#141')).toBeTruthy()
})

it('starts an issue with no live change as a yolo change', () => {
  const onYolo = vi.fn()
  show(issue(7), ok, [], [issue(7)], nothing, nothing, [], onYolo)
  const reader = screen.getByRole('article', { name: 'Issue' })
  fireEvent.click(within(reader).getByRole('button', { name: 'Yolo' }))
  expect(onYolo).toHaveBeenCalledWith(7)
})

it('offers no Yolo on an issue with a live change, and marks it when the change is yolo', () => {
  show(issue(7, { live: true, yolo: true }), ok, [], [issue(7, { live: true, yolo: true }), issue(8)])
  const reader = screen.getByRole('article', { name: 'Issue' })
  expect(within(reader).queryByRole('button', { name: 'Yolo' })).toBeNull()
  expect(within(reader).getByText('yolo')).toBeTruthy()
  expect(within(screen.getByRole('navigation')).getAllByText('yolo')).toHaveLength(1)
})
