// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { Spec } from '@/components/Spec'
import { spokenText, wordAt } from '@/lib/speech'

const files = [
  { path: 'proposal.md', text: 'Hello brave **new** world' },
  { path: 'design.md', text: 'Other text' },
]
vi.mock('@/lib/api', () => ({ api: () => Promise.resolve({ files }) }))

class Utterance {
  onboundary: ((e: { charIndex: number }) => void) | null = null
  onend: (() => void) | null = null
  onerror: (() => void) | null = null
  constructor(public text: string) {}
}

const highlights = new Map<string, { range: Range }>()
const synth = { speak: vi.fn(), cancel: vi.fn(), pause: vi.fn(), resume: vi.fn() }
const spoken = () => synth.speak.mock.calls.at(-1)![0] as Utterance
const marked = () => highlights.get('speaking')?.range.toString()

beforeEach(() => {
  highlights.clear()
  Object.values(synth).forEach((f) => f.mockClear())
  vi.stubGlobal('speechSynthesis', synth)
  vi.stubGlobal('SpeechSynthesisUtterance', Utterance)
  vi.stubGlobal('Highlight', class { constructor(public range: Range) {} })
  vi.stubGlobal('CSS', { highlights })
  Object.assign(window, { speechSynthesis: synth, SpeechSynthesisUtterance: Utterance })
})
afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  Reflect.deleteProperty(window, 'speechSynthesis')
})

const start = async () => {
  render(<Spec number={1} version={0} />)
  fireEvent.click(await screen.findByLabelText('Read aloud'))
}

it('maps a character index to the word spoken', () => {
  const root = document.createElement('div')
  root.innerHTML = '<p>Hello brave</p><p>new <b>world</b></p>'
  const { text, chunks } = spokenText(root)
  expect(text).toBe('Hello brave new  world')
  expect(wordAt(chunks, 6)!.toString()).toBe('brave')
  expect(wordAt(chunks, 11)).toBeNull()
  expect(wordAt(chunks, 17)!.toString()).toBe('world')
})

it('highlights the spoken word, then clears it when reading ends', async () => {
  await start()
  expect(spoken().text).toContain('Hello brave')
  act(() => spoken().onboundary!({ charIndex: 6 }))
  expect(marked()).toBe('brave')
  act(() => spoken().onend!())
  expect(marked()).toBeUndefined()
  expect(screen.getByLabelText('Read aloud')).toBeTruthy()
})

it('pauses, resumes and stops', async () => {
  await start()
  fireEvent.click(screen.getByLabelText('Pause'))
  expect(synth.pause).toHaveBeenCalled()
  fireEvent.click(screen.getByLabelText('Resume'))
  expect(synth.resume).toHaveBeenCalled()
  act(() => spoken().onboundary!({ charIndex: 0 }))
  expect(marked()).toBe('Hello')
  fireEvent.click(screen.getByLabelText('Stop'))
  expect(marked()).toBeUndefined()
  expect(screen.getByLabelText('Read aloud')).toBeTruthy()
})

it('resumes the engine when stopped while paused', async () => {
  await start()
  fireEvent.click(screen.getByLabelText('Pause'))
  synth.resume.mockClear()
  fireEvent.click(screen.getByLabelText('Stop'))
  expect(synth.resume).toHaveBeenCalled()
})

it('stops when another document is picked', async () => {
  await start()
  act(() => spoken().onboundary!({ charIndex: 0 }))
  fireEvent.click(screen.getByText('design.md'))
  expect(synth.cancel).toHaveBeenCalled()
  expect(marked()).toBeUndefined()
  expect(screen.getByLabelText('Read aloud')).toBeTruthy()
})

it('stops when leaving the tab', async () => {
  render(<Spec number={1} version={0} />)
  fireEvent.click(await screen.findByLabelText('Read aloud'))
  cleanup()
  expect(synth.cancel).toHaveBeenCalled()
})

it('reads at the chosen speed', async () => {
  render(<Spec number={1} version={0} />)
  fireEvent.change(await screen.findByLabelText('Speed'), { target: { value: '1.5' } })
  fireEvent.click(screen.getByLabelText('Read aloud'))
  expect((spoken() as unknown as { rate: number }).rate).toBe(1.5)
})

it('continues from the current word at the new speed', async () => {
  await start()
  act(() => spoken().onboundary!({ charIndex: 6 }))
  fireEvent.change(screen.getByLabelText('Speed'), { target: { value: '2' } })
  const next = spoken() as unknown as { text: string; rate: number }
  expect(next.text).toBe('brave  new  world')
  expect(next.rate).toBe(2)
  act(() => spoken().onboundary!({ charIndex: 7 }))
  expect(marked()).toBe('new')
})

it('restarts from the beginning when speed changes before any word is spoken in a new reading', async () => {
  await start()
  act(() => spoken().onboundary!({ charIndex: 6 }))
  fireEvent.click(screen.getByLabelText('Stop'))
  fireEvent.click(screen.getByLabelText('Read aloud'))
  fireEvent.change(screen.getByLabelText('Speed'), { target: { value: '2' } })
  expect(spoken().text).toBe('Hello brave  new  world')
})

it('disables the control when the browser cannot speak', async () => {
  Reflect.deleteProperty(window, 'speechSynthesis')
  render(<Spec number={1} version={0} />)
  expect((await screen.findByLabelText('Read aloud') as HTMLButtonElement).disabled).toBe(true)
  expect((screen.getByLabelText('Speed') as HTMLSelectElement).disabled).toBe(true)
})
