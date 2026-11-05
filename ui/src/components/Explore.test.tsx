// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, expect, it, vi } from 'vitest'
import { CommandBar } from '@/components/CommandBar'
import { Explore } from '@/components/Explore'
import { explore, exploreDraft, exploreFiled } from '@/lib/fixtures'

vi.mock('@/lib/api', () => ({
  api: (path: string, method?: string) => {
    mocked.calls.push(`${method ?? 'GET'} ${path}`)
    if (method === 'POST') return mocked.refuse ? Promise.reject(new Error(mocked.refuse)) : (mocked.onFile?.(), Promise.resolve({}))
    return mocked.gone ? Promise.reject(new Error('issues/140/explore: 404')) : Promise.resolve(mocked.state)
  },
}))
vi.mock('@/components/Terminal', () => ({ Terminal: () => null }))

const mocked = vi.hoisted(() => ({ state: null as unknown, gone: false, calls: [] as string[], refuse: '', onFile: null as null | (() => void) }))

afterEach(() => {
  cleanup()
  mocked.gone = false
  mocked.refuse = ''
  mocked.onFile = null
  mocked.calls = []
})

Element.prototype.scrollIntoView = () => {}

const open = async (state: typeof explore) => {
  mocked.state = state
  const onClose = vi.fn(async () => true)
  const onSend = vi.fn(async () => true)
  const onHide = vi.fn()
  render(<Explore route="issues/140/explore" title="Plan big features" url="https://github.com/o/r/issues/140" onSend={onSend} onHide={onHide} onClose={onClose} />)
  await screen.findByText('explorer · claude/sonnet · $0.52')
  return { onClose, onSend, onHide }
}

it('counts the unfiled drafts on File and triage, which posts to /file', async () => {
  await open(explore)
  const file = screen.getByRole('button', { name: 'File and triage 3 issues' }) as HTMLButtonElement
  expect(file.disabled).toBe(false)
  expect(screen.getByText('3 drafts')).toBeTruthy()
  fireEvent.click(file)
  await waitFor(() => expect(mocked.calls).toContain('POST issues/140/explore/file'))
})

const file = (state: typeof explore, result: Partial<typeof explore>) => {
  mocked.onFile = () => {
    mocked.state = { ...state, ...result }
  }
}

it('says how many issues were filed, links them and keeps the workspace open', async () => {
  const { onClose } = await open(explore)
  const filed = { id: '#160', number: 160, title: 'New one', state: 'waiting', readOnly: false, edited: false, removed: false }
  file(explore, { next: [], filed: [...explore.filed, filed], messages: [...explore.messages, { from: 'factory', text: 'd1 is now #160.' }] })
  fireEvent.click(screen.getByRole('button', { name: 'File and triage 3 issues' }))
  const status = (await screen.findByText(/Filed 1 issue/)).closest('[role=status]') as HTMLElement
  expect(status.textContent).toContain('Filed 1 issue')
  expect(status.textContent).toContain('carry on with the chat or close it')
  expect(within(status).getByRole('link', { name: '#160' }).getAttribute('href')).toBe('https://github.com/o/r/issues/160')
  expect(screen.getByRole('dialog', { name: 'Explore' })).toBeTruthy()
  expect(onClose).not.toHaveBeenCalled()
})

it('shows why a filing stopped', async () => {
  await open(explore)
  file(explore, { next: [], messages: [...explore.messages, { from: 'factory', text: 'Filing stopped: gh failed' }] })
  fireEvent.click(screen.getByRole('button', { name: 'File and triage 3 issues' }))
  expect((await screen.findByRole('alert')).textContent).toBe('Filing stopped: gh failed')
  expect(screen.queryByText(/Filed/)).toBeNull()
})

it('shows the error when the file request is refused', async () => {
  await open(explore)
  mocked.refuse = 'the explorer is busy'
  fireEvent.click(screen.getByRole('button', { name: 'File and triage 3 issues' }))
  expect((await screen.findByRole('alert')).textContent).toBe('the explorer is busy')
})

it('disables File and triage while the explorer is busy', async () => {
  await open({ ...explore, busy: true })
  expect((screen.getByRole('button', { name: 'File and triage 3 issues' }) as HTMLButtonElement).disabled).toBe(true)
})

it('marks pending edits and strikes through pending removals', async () => {
  await open(exploreFiled)
  expect(screen.getByText('#150 · waiting · edited')).toBeTruthy()
  expect(screen.getByText('Count sub-issues in the header').className).toContain('line-through')
  expect(screen.getByText(/#150 is edited/).className).toContain('text-muted-foreground')
})

it('sends the reply on Enter', async () => {
  const { onSend } = await open(explore)
  const box = screen.getByRole('textbox', { name: 'Reply' })
  fireEvent.change(box, { target: { value: 'Add a test\nwith a second line' } })
  fireEvent.keyDown(box, { key: 'Enter' })
  expect(onSend).toHaveBeenCalledWith('Add a test\nwith a second line')
})

it('inserts a line break on Shift+Enter without sending', async () => {
  const { onSend } = await open(explore)
  const box = screen.getByRole('textbox', { name: 'Reply' })
  fireEvent.change(box, { target: { value: 'Add a test' } })
  expect(fireEvent.keyDown(box, { key: 'Enter', shiftKey: true })).toBe(true)
  expect(onSend).not.toHaveBeenCalled()
})

it('does not send on Enter during IME composition', async () => {
  const { onSend } = await open(explore)
  const box = screen.getByRole('textbox', { name: 'Reply' })
  fireEvent.change(box, { target: { value: 'にほんご' } })
  fireEvent.keyDown(box, { key: 'Enter', isComposing: true })
  expect(onSend).not.toHaveBeenCalled()
})

it('disables the reply while the explorer is busy', async () => {
  await open({ ...explore, busy: true, activity: 'Reading drive.rs' })
  expect(screen.getByText('Reading drive.rs')).toBeTruthy()
  expect((screen.getByRole('textbox', { name: 'Reply' }) as HTMLTextAreaElement).disabled).toBe(true)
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
  const box = screen.getByRole('textbox', { name: 'Reply' }) as HTMLTextAreaElement
  fireEvent.change(box, { target: { value: 'Add a test\nwith a second line' } })
  fireEvent.keyDown(box, { key: 'Enter' })
  await waitFor(() => expect(onSend).toHaveBeenCalled())
  await waitFor(() => expect((screen.getByRole('textbox', { name: 'Reply' }) as HTMLTextAreaElement).disabled).toBe(false))
  expect((screen.getByRole('textbox', { name: 'Reply' }) as HTMLTextAreaElement).value).toBe('Add a test\nwith a second line')
})

it('says the chat has ended when the session is gone', async () => {
  mocked.gone = true
  render(<Explore route="issues/140/explore" title="Plan big features" onSend={vi.fn(async () => true)} onHide={vi.fn()} onClose={vi.fn(async () => true)} />)
  await screen.findByText(/This chat has ended/)
  expect(screen.queryByRole('textbox', { name: 'Reply' })).toBeNull()
})

const openDraft = async (state: typeof exploreDraft) => {
  mocked.state = state
  const onClose = vi.fn(async () => true)
  const onParent = vi.fn()
  const view = render(<Explore route="explore/d1" onSend={vi.fn(async () => true)} onHide={vi.fn()} onClose={onClose} onParent={onParent} />)
  await screen.findByText('explorer · claude/sonnet · $0.12')
  return { onClose, onParent, view }
}

it("offers to explore the command bar's text, and closes the bar", () => {
  const onExplore = vi.fn()
  const onClose = vi.fn()
  render(<CommandBar issues={[]} reload={async () => {}} track={(_, run) => run()} onClose={onClose} onExplore={onExplore} />)
  expect(screen.queryByRole('button', { name: /^Explore/ })).toBeNull()
  fireEvent.change(screen.getByRole('textbox', { name: 'Idea' }), { target: { value: ' offline mode ' } })
  fireEvent.click(screen.getByRole('button', { name: 'Explore ‘offline mode’' }))
  expect(onExplore).toHaveBeenCalledWith('offline mode')
  expect(onClose).toHaveBeenCalled()
})

it('polls the draft route and heads an untitled exploration "New exploration"', async () => {
  await openDraft(exploreDraft)
  expect(mocked.calls).toContain('GET explore/d1')
  expect(screen.getByRole('heading', { name: 'New exploration' })).toBeTruthy()
  expect(screen.queryByTitle(/Open issue/)).toBeNull()
  fireEvent.click(screen.getByRole('button', { name: 'File and triage 2 issues' }))
  await waitFor(() => expect(mocked.calls).toContain('POST explore/d1/file'))
})

it('heads the exploration with the proposed title', async () => {
  await openDraft({ ...exploreDraft, title: 'Work offline' })
  expect(screen.getByRole('heading', { name: 'Work offline' })).toBeTruthy()
})

it('names the parent once it exists', async () => {
  const { onParent } = await openDraft({ ...exploreDraft, title: 'Work offline', number: 170 })
  expect(screen.getByTitle('Open issue #170').textContent).toBe('#170')
  expect(onParent).toHaveBeenCalledWith(170)
})

it('asks before discarding an unfiled exploration, and discards once confirmed', async () => {
  const { onClose } = await openDraft(exploreDraft)
  fireEvent.click(screen.getByRole('button', { name: 'Close' }))
  expect(onClose).not.toHaveBeenCalled()
  const dialog = screen.getByRole('dialog', { name: 'Discard this exploration?' })
  fireEvent.click(within(dialog).getByRole('button', { name: 'Discard' }))
  await waitFor(() => expect(onClose).toHaveBeenCalled())
})

it('closes an exploration nobody has written in at once', async () => {
  const { onClose } = await openDraft({ ...exploreDraft, messages: [{ from: 'explorer', text: 'What shall we build?' }], next: [] })
  fireEvent.click(screen.getByRole('button', { name: 'Close' }))
  expect(onClose).toHaveBeenCalled()
  expect(screen.queryByText(/Discard this exploration/)).toBeNull()
})

it('hides on Hide and on Escape with drafts unfiled, asking nothing and never deleting', async () => {
  const { onClose, onHide } = await open(explore)
  fireEvent.click(screen.getByRole('button', { name: 'Hide' }))
  expect(onHide).toHaveBeenCalledTimes(1)
  fireEvent.keyDown(screen.getByRole('dialog', { name: 'Explore' }), { key: 'Escape' })
  expect(onHide).toHaveBeenCalledTimes(2)
  expect(screen.queryByText(/Close the chat/)).toBeNull()
  expect(onClose).not.toHaveBeenCalled()
  expect(mocked.calls).not.toContain('DELETE issues/140/explore')
})
