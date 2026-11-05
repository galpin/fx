// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, expect, it, vi } from 'vitest'
import { AgentPanel } from '@/components/AgentPanel'
import type { Run } from '@/lib/runs'

afterEach(cleanup)

const asking: Run = {
  number: 12,
  branch: 'fx/12',
  proposal: null,
  summary: '',
  pull: null,
  step: 'lead',
  lane: 'build',
  stop: 'ask',
  detail: { question: 'Which way?', options: ['Left', 'Right'], recommended: 'Right' },
  driven: false,
  yolo: false,
  attempts: [],
  usd: 0,
}

it('opens the workspace to answer a question', () => {
  const onExpand = vi.fn()
  const onDecide = vi.fn()
  render(<AgentPanel run={asking} issue={undefined} onExpand={onExpand} onClose={() => {}} onDecide={onDecide} onResume={() => {}} />)
  expect(screen.getByText('Which way?')).toBeTruthy()
  fireEvent.click(screen.getByRole('button', { name: 'Answer' }))
  expect(onExpand).toHaveBeenCalled()
  expect(onDecide).not.toHaveBeenCalled()
})

const waiting = (over: Partial<Run>): Run => ({ ...asking, stop: null, detail: null, ...over })

function renderPanel(run: Run) {
  const onDecide = vi.fn()
  render(<AgentPanel run={run} issue={undefined} onExpand={() => {}} onClose={() => {}} onDecide={onDecide} onResume={() => {}} />)
  return onDecide
}

function dropAfterConfirm(onDecide: ReturnType<typeof vi.fn>) {
  fireEvent.click(screen.getByRole('button', { name: 'Drop' }))
  expect(screen.getByText('Throw this change away?')).toBeTruthy()
  expect(onDecide).not.toHaveBeenCalled()
  fireEvent.click(screen.getAllByRole('button', { name: 'Drop' })[1])
  expect(onDecide).toHaveBeenCalledWith('drop')
}

it('drops a change waiting on a question after confirming', () => {
  dropAfterConfirm(renderPanel(asking))
})

it('offers Resume and Drop on a change with no stop', () => {
  const onDecide = renderPanel(waiting({}))
  expect(screen.getByRole('button', { name: 'Resume' })).toBeTruthy()
  dropAfterConfirm(onDecide)
})

it('drops a change waiting at Merge after confirming', () => {
  dropAfterConfirm(renderPanel(waiting({ stop: 'merge', detail: 'feat: add drop' })))
})

it('drops a change waiting at a checkpoint after confirming', () => {
  dropAfterConfirm(renderPanel(waiting({ stop: 'checkpoint' })))
})

it('offers no Drop while a command drives the change', () => {
  renderPanel({ ...asking, driven: true, stop: 'approve', detail: null, summary: 'Done' })
  expect(screen.queryByRole('button', { name: 'Drop' })).toBeNull()
})

const drivenNote = 'Waiting for an answer in the terminal (fx go)'

it.each([
  ['ask', { stop: 'ask' as const, detail: asking.detail }],
  ['approve', { stop: 'approve' as const, detail: null, summary: 'Done' }],
  ['merge', { stop: 'merge' as const, detail: 'feat: add drop' }],
])('says why a driven %s stop has no buttons', (_, over) => {
  renderPanel({ ...asking, driven: true, ...over })
  expect(screen.getByText(drivenNote)).toBeTruthy()
  expect(screen.getAllByRole('button').map((b) => b.getAttribute('aria-label'))).toEqual(['Open workspace', 'Close'])
})

it('shows no line for a driven change with no stop', () => {
  renderPanel({ ...waiting({}), driven: true })
  expect(screen.queryByText(drivenNote)).toBeNull()
  expect(screen.queryByRole('button', { name: 'Resume' })).toBeNull()
})

it('brings the buttons back once nothing drives the change', () => {
  const run = { ...asking, driven: true, stop: 'approve' as const, detail: null, summary: 'Done' }
  const { rerender } = render(<AgentPanel run={run} issue={undefined} onExpand={() => {}} onClose={() => {}} onDecide={() => {}} onResume={() => {}} />)
  expect(screen.queryByRole('button', { name: 'Approve' })).toBeNull()
  rerender(<AgentPanel run={{ ...run, driven: false }} issue={undefined} onExpand={() => {}} onClose={() => {}} onDecide={() => {}} onResume={() => {}} />)
  expect(screen.getByRole('button', { name: 'Approve' })).toBeTruthy()
  expect(screen.queryByText(drivenNote)).toBeNull()
})
