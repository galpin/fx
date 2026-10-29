// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { App } from '@/App'
import { api } from '@/lib/api'
import { issue, questions } from '@/lib/fixtures'

vi.hoisted(() => {
  window.matchMedia = () => ({ matches: false, addEventListener() {}, removeEventListener() {} }) as unknown as MediaQueryList
})

vi.mock('@/lib/api', () => ({ token: () => '', api: vi.fn() }))
vi.mock('@/lib/events', () => ({
  useEvents: () => ({ events: [], open: false, unseen: 0, toggle: () => {} }),
}))

beforeEach(() => {
  HTMLCanvasElement.prototype.getContext = () => null
  Element.prototype.scrollIntoView = () => {}
})

afterEach(() => {
  cleanup()
  vi.mocked(api).mockReset()
})

function serve({ failAnswers = false }: { failAnswers?: boolean } = {}) {
  const calls: string[] = []
  let finishTriage = () => {}
  vi.mocked(api).mockImplementation(async (path, method = 'GET') => {
    calls.push(`${method} ${path}`)
    if (path === 'issues') return { repo: 'galpin/factory', issues: [issue(7, { questions })] }
    if (path === 'runs') return { limit: 1, running: 0, runs: [] }
    if (path === 'issues/7/answers' && failAnswers) throw new Error('answers refused')
    if (path === 'issues/7/triage') await new Promise<void>((done) => (finishTriage = done))
    return {}
  })
  return { calls, finishTriage: () => finishTriage() }
}

async function submitAnswers() {
  fireEvent.click(await screen.findByRole('radio', { name: /GitHub comments/ }))
  fireEvent.change(screen.getByRole('textbox', { name: 'What should happen to the old data?' }), { target: { value: 'Keep them' } })
  fireEvent.click(screen.getByRole('button', { name: 'Submit answers' }))
}

it('posts the answers, then triages, and hides the form while triage runs', async () => {
  const { calls, finishTriage } = serve()
  render(<App />)
  await submitAnswers()
  await waitFor(() => expect(calls).toContain('POST issues/7/triage'))
  expect(calls.indexOf('POST issues/7/answers')).toBeLessThan(calls.indexOf('POST issues/7/triage'))
  expect(screen.queryByRole('region', { name: 'Questions' })).toBeNull()
  finishTriage()
  await waitFor(() => expect(screen.getByRole('region', { name: 'Questions' })).toBeTruthy())
})

it('does not triage when posting the answers fails, and keeps the form', async () => {
  const { calls } = serve({ failAnswers: true })
  render(<App />)
  await submitAnswers()
  expect(await screen.findByRole('alert')).toBeTruthy()
  expect(calls).toContain('POST issues/7/answers')
  expect(calls).not.toContain('POST issues/7/triage')
  expect(screen.getByRole('region', { name: 'Questions' })).toBeTruthy()
})
