// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, expect, it, vi } from 'vitest'
import { Questions } from '@/components/Questions'
import { questions } from '@/lib/fixtures'

afterEach(cleanup)

const submit = () => screen.getByRole('button', { name: 'Submit answers' }) as HTMLButtonElement

it('marks and preselects the recommended option, and holds Submit until the open question has text', () => {
  render(<Questions questions={questions} onAnswer={async () => true} />)
  expect(screen.getByText('Recommended')).toBeTruthy()
  expect((screen.getByRole('radio', { name: /GitHub comments/ }) as HTMLInputElement).checked).toBe(true)
  expect(submit().disabled).toBe(true)
  fireEvent.change(screen.getByRole('textbox'), { target: { value: '  keep it  ' } })
  expect(submit().disabled).toBe(false)
})

it('posts one pick per question in order', () => {
  const onAnswer = vi.fn(async () => true)
  render(<Questions questions={questions} onAnswer={onAnswer} />)
  fireEvent.click(screen.getByRole('radio', { name: 'SQLite' }))
  fireEvent.change(screen.getByRole('textbox'), { target: { value: 'keep it' } })
  fireEvent.click(submit())
  expect(onAnswer).toHaveBeenCalledWith(['SQLite', 'keep it'])
})
