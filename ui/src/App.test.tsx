// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { App } from '@/App'
import { api } from '@/lib/api'
import { explore, exploreDraft, issue, questions, run, sessions } from '@/lib/fixtures'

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
  vi.useRealTimers()
  vi.mocked(api).mockReset()
})

function serve({ failAnswers = false }: { failAnswers?: boolean } = {}) {
  const calls: string[] = []
  let finishTriage = () => {}
  vi.mocked(api).mockImplementation(async (path, method = 'GET') => {
    calls.push(`${method} ${path}`)
    if (path === 'issues') return { repo: 'galpin/factory', issues: [issue(7, { questions })] }
    if (path === 'runs') return { limit: 1, running: 0, runs: [] }
    if (path === 'explore') return []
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

function serveIdea({ failTriage = false }: { failTriage?: boolean } = {}) {
  const calls: string[] = []
  let filed = false
  let finishTriage = () => {}
  vi.mocked(api).mockImplementation(async (path, method = 'GET') => {
    calls.push(`${method} ${path}`)
    if (path === 'issues' && method === 'POST') {
      filed = true
      return { number: 8 }
    }
    if (path === 'issues') return { repo: 'galpin/factory', issues: filed ? [issue(8)] : [] }
    if (path === 'runs') return { limit: 1, running: 0, runs: [] }
    if (path === 'explore') return []
    if (path === 'issues/8/triage' && failTriage) throw new Error('triage refused')
    if (path === 'issues/8/triage') await new Promise<void>((done) => (finishTriage = done))
    return {}
  })
  return { calls, finishTriage: () => finishTriage() }
}

async function addIdea(text: string) {
  fireEvent.keyDown(document.body, { key: 'n' })
  fireEvent.change(screen.getByRole('textbox', { name: 'Idea' }), { target: { value: text } })
  fireEvent.keyDown(screen.getByRole('textbox', { name: 'Idea' }), { key: 'Enter' })
}

it("shows Triaging… in the reader while the command bar's triage runs", async () => {
  const { calls, finishTriage } = serveIdea()
  render(<App />)
  await addIdea('Work offline')
  await waitFor(() => expect(calls).toContain('POST issues/8/triage'))
  await screen.findByRole('heading', { name: 'Issue 8' })
  expect(screen.queryByRole('button', { name: 'Queue' })).toBeNull()
  expect(screen.queryByRole('button', { name: 'Triage' })).toBeNull()
  finishTriage()
  await waitFor(() => expect(screen.getByRole('button', { name: 'Triage' })).toBeTruthy())
})

it("brings back Triage in the reader when the command bar's triage fails", async () => {
  const { calls } = serveIdea({ failTriage: true })
  render(<App />)
  await addIdea('Work offline')
  await waitFor(() => expect(calls).toContain('POST issues/8/triage'))
  await waitFor(() => expect(screen.getByRole('button', { name: 'Triage' })).toBeTruthy())
})

it('reloads runs every second while a stopped run is held, and every 60 once it is let go', async () => {
  vi.useFakeTimers()
  const canvas: unknown = new Proxy(() => canvas, { get: () => canvas, set: () => true })
  HTMLCanvasElement.prototype.getContext = () => canvas as never
  Element.prototype.getAnimations = () => []
  let held = true
  vi.mocked(api).mockImplementation(async (path) => {
    if (path === 'issues') return { repo: 'galpin/factory', issues: [] }
    if (path === 'runs') return { limit: 1, running: 0, runs: [run(7, { stop: 'ask', driven: held })] }
    if (path === 'explore') return []
    return {}
  })
  const runReads = () => vi.mocked(api).mock.calls.filter(([path]) => path === 'runs').length
  render(<App />)
  await act(() => vi.advanceTimersByTimeAsync(0))
  expect(runReads()).toBe(1)
  await act(() => vi.advanceTimersByTimeAsync(1_000))
  expect(runReads()).toBe(2)
  await act(() => vi.advanceTimersByTimeAsync(1_000))
  expect(runReads()).toBe(3)
  held = false
  await act(() => vi.advanceTimersByTimeAsync(1_000))
  expect(runReads()).toBe(4)
  await act(() => vi.advanceTimersByTimeAsync(1_000))
  expect(runReads()).toBe(4)
  await act(() => vi.advanceTimersByTimeAsync(59_000))
  expect(runReads()).toBe(5)
})

it('fades the Running card while the project menu is open on Agents', async () => {
  serve()
  render(<App />)
  fireEvent.click(await screen.findByRole('button', { name: 'Agents' }))
  const running = screen.getByRole('navigation', { name: 'Running and queue' })
  expect(running.className).not.toContain('opacity-0')
  fireEvent.click(screen.getByRole('button', { name: 'galpin/factory' }))
  expect(running.className).toContain('opacity-0')
  expect(running.getAttribute('inert')).not.toBeNull()
  fireEvent.keyDown(document.body, { key: 'Escape' })
  expect(running.className).not.toContain('opacity-0')
})

it('titles the tab with the project once it loads, and "fx" until then', async () => {
  serve()
  render(<App />)
  expect(document.title).toBe('fx')
  await waitFor(() => expect(document.title).toBe('galpin/factory - fx'))
})

it('lists the open sessions, opens one from its row and keeps it listed when hidden', async () => {
  const calls: string[] = []
  vi.mocked(api).mockImplementation(async (path, method = 'GET') => {
    calls.push(`${method} ${path}`)
    if (path === 'issues') return { repo: 'galpin/factory', issues: [issue(140)] }
    if (path === 'runs') return { limit: 1, running: 0, runs: [] }
    if (path === 'explore') return sessions
    if (path === 'issues/140/explore') return explore
    if (path === 'explore/d2') return exploreDraft
    return {}
  })
  render(<App />)
  const rows = (await screen.findAllByRole('region', { name: 'Exploring' }))[1]
  fireEvent.click(within(rows).getByRole('button', { name: /Plan big features/ }))
  const dialog = await screen.findByRole('dialog', { name: 'Explore' })
  fireEvent.click(within(dialog).getByRole('button', { name: 'Hide' }))
  expect(screen.queryByRole('dialog', { name: 'Explore' })).toBeNull()
  expect(within(rows).getAllByRole('listitem')).toHaveLength(2)
  expect(calls).not.toContain('DELETE issues/140/explore')

  fireEvent.click(within(rows).getByRole('button', { name: /New exploration/ }))
  await screen.findByRole('dialog', { name: 'Explore' })
  expect(calls).toContain('GET explore/d2')
  fireEvent.keyDown(document.body, { key: 'Escape' })
  expect(screen.queryByRole('dialog', { name: 'Explore' })).toBeNull()
  expect(calls).not.toContain('DELETE explore/d2')
})

it('cancels the discard confirmation on Escape and keeps the dialog and session', async () => {
  const calls: string[] = []
  vi.mocked(api).mockImplementation(async (path, method = 'GET') => {
    calls.push(`${method} ${path}`)
    if (path === 'issues') return { repo: 'galpin/factory', issues: [issue(140)] }
    if (path === 'runs') return { limit: 1, running: 0, runs: [] }
    if (path === 'explore') return sessions
    if (path === 'issues/140/explore') return explore
    return {}
  })
  render(<App />)
  const rows = (await screen.findAllByRole('region', { name: 'Exploring' }))[1]
  fireEvent.click(within(rows).getByRole('button', { name: /Plan big features/ }))
  const dialog = await screen.findByRole('dialog', { name: 'Explore' })
  fireEvent.click(await within(dialog).findByRole('button', { name: 'Close' }))
  await screen.findByText(/Close the chat/)
  fireEvent.keyDown(screen.getByRole('button', { name: /Keep/ }), { key: 'Escape' })
  expect(screen.queryByText(/Close the chat/)).toBeNull()
  expect(screen.getByRole('dialog', { name: 'Explore' })).toBeTruthy()
  expect(calls).not.toContain('DELETE issues/140/explore')
})
