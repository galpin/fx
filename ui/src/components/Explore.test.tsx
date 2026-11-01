// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, expect, it, vi } from 'vitest'
import { Explore } from '@/components/Explore'
import { explore } from '@/lib/fixtures'

vi.mock('@/lib/api', () => ({
  api: () => (mocked.gone ? Promise.reject(new Error('issues/140/explore: 404')) : Promise.resolve(mocked.state)),
}))
vi.mock('@/components/Terminal', () => ({ Terminal: () => null }))

const mocked = vi.hoisted(() => ({ state: null as unknown, gone: false }))

afterEach(() => {
  cleanup()
  mocked.gone = false
})

Element.prototype.scrollIntoView = () => {}

const open = async (state: typeof explore) => {
  mocked.state = state
  const onClose = vi.fn(async () => true)
  const onSend = vi.fn(async () => true)
  render(<Explore number={140} title="Plan big features" onSend={onSend} onClose={onClose} />)
  await screen.findByText('explorer · claude/sonnet · $0.52')
  return { onClose, onSend }
}

it('counts the unfiled drafts on a disabled File and triage', async () => {
  await open(explore)
  const file = screen.getByRole('button', { name: 'File and triage 3 issues' }) as HTMLButtonElement
  expect(file.disabled).toBe(true)
  expect(screen.getByText('3 drafts')).toBeTruthy()
})

it('sends the reply on Enter', async () => {
  const { onSend } = await open(explore)
  const box = screen.getByRole('textbox', { name: 'Reply' })
  fireEvent.change(box, { target: { value: 'Add a test' } })
  fireEvent.keyDown(box, { key: 'Enter' })
  expect(onSend).toHaveBeenCalledWith('Add a test')
})

it('disables the reply while the explorer is busy', async () => {
  await open({ ...explore, busy: true, activity: 'Reading drive.rs' })
  expect(screen.getByText('Reading drive.rs')).toBeTruthy()
  expect((screen.getByRole('textbox', { name: 'Reply' }) as HTMLInputElement).disabled).toBe(true)
})

it('asks before closing with unfiled drafts, and closes once confirmed', async () => {
  const { onClose } = await open(explore)
  fireEvent.click(screen.getByRole('button', { name: 'Close' }))
  expect(onClose).not.toHaveBeenCalled()
  const dialog = screen.getByRole('dialog', { name: /Close the chat\?/ })
  expect(dialog.textContent).toContain("Close the chat? 3 drafts aren't filed and will be lost.")
  fireEvent.click(within(dialog).getByRole('button', { name: 'Close' }))
  await waitFor(() => expect(onClose).toHaveBeenCalled())
})

it('closes at once with no drafts', async () => {
  const { onClose } = await open({ ...explore, next: [] })
  fireEvent.click(screen.getByRole('button', { name: 'Close' }))
  expect(onClose).toHaveBeenCalled()
  expect(screen.queryByText(/Close the chat/)).toBeNull()
})

it('keeps the reply when sending fails', async () => {
  const { onSend } = await open(explore)
  onSend.mockResolvedValueOnce(false)
  const box = screen.getByRole('textbox', { name: 'Reply' }) as HTMLInputElement
  fireEvent.change(box, { target: { value: 'Add a test' } })
  fireEvent.keyDown(box, { key: 'Enter' })
  await waitFor(() => expect(onSend).toHaveBeenCalled())
  await waitFor(() => expect((screen.getByRole('textbox', { name: 'Reply' }) as HTMLInputElement).disabled).toBe(false))
  expect((screen.getByRole('textbox', { name: 'Reply' }) as HTMLInputElement).value).toBe('Add a test')
})

it('says the chat has ended when the session is gone', async () => {
  mocked.gone = true
  render(<Explore number={140} title="Plan big features" onSend={vi.fn(async () => true)} onClose={vi.fn(async () => true)} />)
  await screen.findByText(/This chat has ended/)
  expect(screen.queryByRole('textbox', { name: 'Reply' })).toBeNull()
})
