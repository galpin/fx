// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { Workspace } from '@/components/Workspace'
import type { Run } from '@/lib/runs'

vi.mock('@/lib/api', () => ({ api: () => Promise.resolve({ files: [], diff: '', recent: null }) }))
vi.mock('@/components/Terminal', () => ({ Terminal: () => null }))

const run = (over: Partial<Run>): Run => ({
  number: 12,
  branch: 'fx/12',
  proposal: null,
  summary: '',
  pull: null,
  step: 'lead',
  lane: 'build',
  stop: null,
  detail: null,
  driven: false,
  attempts: [],
  usd: 0,
  ...over,
})

const asking = run({ stop: 'ask', detail: { question: 'Which way?', options: ['Left', 'Right'], recommended: 'Right' } })

const open = (r: Run) => {
  const onDecide = vi.fn()
  const onResume = vi.fn()
  render(<Workspace run={r} issue={undefined} version={0} onCollapse={() => {}} onClose={() => {}} onDecide={onDecide} onResume={onResume} />)
  return { onDecide, onResume }
}

afterEach(cleanup)

describe('Workspace', () => {
  it('answers a question by choosing an option', () => {
    const { onDecide } = open(asking)
    expect(screen.getByText('· recommended')).toBeTruthy()
    fireEvent.click(screen.getByRole('button', { name: /Right/ }))
    expect(onDecide).toHaveBeenCalledWith('answer', { answer: 'Right' })
  })

  it('answers a question in the person’s own words', () => {
    const { onDecide } = open(asking)
    fireEvent.click(screen.getByRole('button', { name: 'Answer in your own words' }))
    fireEvent.change(screen.getByRole('textbox', { name: 'Answer' }), { target: { value: 'Neither' } })
    fireEvent.click(screen.getByRole('button', { name: 'Answer' }))
    expect(onDecide).toHaveBeenCalledWith('answer', { answer: 'Neither' })
  })

  it('resumes a stopped run', () => {
    const { onResume } = open(run({}))
    fireEvent.click(screen.getByRole('button', { name: 'Resume' }))
    expect(onResume).toHaveBeenCalled()
  })

  it.each([
    ['driven', run({ driven: true, stop: 'ask', detail: asking.detail })],
    ['failed', run({ step: 'failed', detail: 'boom' })],
  ])('offers nothing to answer on a %s run', (_, r) => {
    open(r)
    expect(screen.queryByRole('button', { name: 'Resume' })).toBeNull()
    expect(screen.queryByRole('button', { name: 'Answer in your own words' })).toBeNull()
  })
})
