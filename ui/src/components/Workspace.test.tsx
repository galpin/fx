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
  yolo: false,
  decision: null,
  attempts: [],
  usd: 0,
  ...over,
})

const asking = run({ stop: 'ask', detail: { question: 'Which way?', options: ['Left', 'Right'], recommended: 'Right' } })

const open = (r: Run) => {
  const onDecide = vi.fn()
  const onResume = vi.fn()
  const onCollapse = vi.fn()
  render(<Workspace run={r} issue={undefined} version={0} onCollapse={onCollapse} onClose={() => {}} onDecide={onDecide} onResume={onResume} />)
  return { onDecide, onResume, onCollapse }
}

afterEach(cleanup)

describe('Workspace', () => {
  it('marks a yolo change in its header and no other', () => {
    open(run({ yolo: true }))
    expect(screen.getByText('yolo')).toBeTruthy()
    cleanup()
    open(run({}))
    expect(screen.queryByText('yolo')).toBeNull()
  })

  it('opens on the question with the recommended option chosen', () => {
    const { onDecide } = open(asking)
    expect(screen.getAllByRole('tab').map((t) => t.textContent)).toEqual(['Question', 'Spec', 'Changes', 'Terminal'])
    expect(screen.getByRole('tab', { name: 'Question' }).getAttribute('aria-selected')).toBe('true')
    expect(screen.getByText('Which way?')).toBeTruthy()
    fireEvent.click(screen.getByRole('button', { name: 'Answer' }))
    expect(onDecide).toHaveBeenCalledWith('answer', { answer: 'Right' })
  })

  it('answers with the chosen option', () => {
    const { onDecide } = open(asking)
    fireEvent.click(screen.getByRole('radio', { name: /Left/ }))
    fireEvent.click(screen.getByRole('button', { name: 'Answer' }))
    expect(onDecide).toHaveBeenCalledWith('answer', { answer: 'Left' })
  })

  it('answers in the person’s own words', () => {
    const { onDecide } = open(asking)
    fireEvent.change(screen.getByRole('textbox', { name: 'Or in your own words' }), { target: { value: 'Neither' } })
    expect((screen.getByRole('radio', { name: /Right/ }) as HTMLInputElement).checked).toBe(false)
    fireEvent.click(screen.getByRole('button', { name: 'Answer' }))
    expect(onDecide).toHaveBeenCalledWith('answer', { answer: 'Neither' })
  })

  it('goes back to the question from the footer', () => {
    open(asking)
    fireEvent.click(screen.getByRole('tab', { name: 'Spec' }))
    const answers = screen.getAllByRole('button', { name: 'Answer' })
    expect(answers).toHaveLength(1)
    fireEvent.click(answers[0])
    expect(screen.getByRole('tab', { name: 'Question' }).getAttribute('aria-selected')).toBe('true')
  })

  it('drops the tab once the question is answered', () => {
    const { rerender } = render(<Workspace run={asking} issue={undefined} version={0} onCollapse={() => {}} onClose={() => {}} onDecide={() => {}} onResume={() => {}} />)
    rerender(<Workspace run={run({ driven: true, step: 'step' })} issue={undefined} version={0} onCollapse={() => {}} onClose={() => {}} onDecide={() => {}} onResume={() => {}} />)
    expect(screen.queryByRole('tab', { name: 'Question' })).toBeNull()
    expect(screen.getByRole('tab', { name: 'Spec' }).getAttribute('aria-selected')).toBe('true')
  })

  it('approves and collapses at once', () => {
    const { onDecide, onCollapse } = open(run({ stop: 'approve' }))
    fireEvent.click(screen.getByRole('button', { name: 'Approve' }))
    expect(onDecide).toHaveBeenCalledWith('approve')
    expect(onCollapse).toHaveBeenCalledTimes(1)
  })

  it('goes on without collapsing', () => {
    const { onDecide, onCollapse } = open(run({ stop: 'checkpoint' }))
    fireEvent.click(screen.getByRole('button', { name: 'Go on' }))
    expect(onDecide).toHaveBeenCalledWith('go_on')
    expect(onCollapse).not.toHaveBeenCalled()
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
    expect(screen.queryByRole('tab', { name: 'Question' })).toBeNull()
  })

  it('shows Changes before anything has changed', () => {
    open(run({ driven: true }))
    fireEvent.click(screen.getByRole('tab', { name: 'Changes' }))
    expect(screen.getByText('Nothing changed yet.')).toBeTruthy()
  })
})
