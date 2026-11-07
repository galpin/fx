// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react'
import { afterEach, expect, it } from 'vitest'
import type { Decision } from '@/lib/issues'
import { ReviewNeeded } from '@/components/ReviewNeeded'

afterEach(cleanup)

const decision: Decision = { spec: 'no', spec_reason: 'Copy only.', human: 'merge', human_reason: 'It touches package.json.', floors: ['ui/package.json'] }

it('shows spec, human, their reasons and the floors', () => {
  render(<ReviewNeeded decision={decision} />)
  const list = screen.getByLabelText('Review needed')
  expect(list.textContent).toContain('no · Copy only.')
  expect(list.textContent).toContain('merge · It touches package.json.')
  expect(list.textContent).toContain('ui/package.json')
})

it('shows nothing without a decision', () => {
  const { container } = render(<ReviewNeeded decision={null} />)
  expect(container.firstChild).toBeNull()
})
