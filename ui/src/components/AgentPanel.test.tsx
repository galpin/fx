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
