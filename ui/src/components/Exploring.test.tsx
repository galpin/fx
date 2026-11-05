// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import { afterEach, expect, it, vi } from 'vitest'
import { Exploring } from '@/components/Exploring'
import { sessions } from '@/lib/fixtures'

afterEach(cleanup)

it('lists a row for each session with its number, drafts, working mark and cost', () => {
  render(<Exploring sessions={sessions} onOpen={vi.fn()} />)
  const [first, second] = screen.getAllByRole('listitem')
  expect(first.textContent).toContain('#140')
  expect(first.textContent).toContain('Plan big features')
  expect(first.textContent).toContain('3 drafts')
  expect(first.textContent).toContain('$0.52')
  expect(within(first).getByRole('img', { name: 'Working' })).toBeTruthy()
  expect(second.textContent).toContain('New exploration')
  expect(second.textContent).not.toContain('draft')
  expect(second.textContent).not.toContain('#')
  expect(within(second).queryByRole('img', { name: 'Working' })).toBeNull()
})

it('opens the session of the row chosen', () => {
  const onOpen = vi.fn()
  render(<Exploring sessions={sessions} onOpen={onOpen} />)
  fireEvent.click(screen.getByRole('button', { name: /New exploration/ }))
  expect(onOpen).toHaveBeenCalledWith(sessions[1])
})

it('says nothing is exploring without sessions', () => {
  render(<Exploring sessions={[]} onOpen={vi.fn()} />)
  expect(screen.getByText('Nothing exploring.')).toBeTruthy()
  expect(screen.queryAllByRole('listitem')).toHaveLength(0)
})
