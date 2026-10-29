// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, expect, it, vi } from 'vitest'
import { Issues } from '@/components/Issues'
import { issue } from '@/lib/fixtures'

afterEach(cleanup)

Element.prototype.scrollIntoView = () => {}

const nothing = () => {}
const ok = async () => true

const show = (item: ReturnType<typeof issue>, onRemove = ok) =>
  render(
    <Issues
      issues={[item]}
      runs={[]}
      selected={item.number}
      onSelect={nothing}
      onQueue={nothing}
      onUnqueue={nothing}
      triaging={[]}
      onTriage={nothing}
      onOpenAgents={nothing}
      onEdit={ok}
      onComment={ok}
      onAnswer={ok}
      onRemove={onRemove}
      onCreate={ok}
      composing={false}
      onCompose={nothing}
    />,
  )

it('asks before removing, then removes the issue', () => {
  const onRemove = vi.fn(ok)
  show(issue(7), onRemove)
  fireEvent.click(screen.getByRole('button', { name: 'Remove' }))
  expect(onRemove).not.toHaveBeenCalled()
  expect(screen.getByText(/Remove this issue\?/)).toBeTruthy()
  fireEvent.click(screen.getAllByRole('button', { name: 'Remove' })[1])
  expect(onRemove).toHaveBeenCalledWith(7)
})

it('offers no Remove on an issue with a live change', () => {
  show(issue(7, { live: true }))
  expect(screen.queryByRole('button', { name: 'Remove' })).toBeNull()
})
