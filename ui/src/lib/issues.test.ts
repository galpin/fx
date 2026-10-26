import { describe, expect, it } from 'vitest'
import { createIssue, write } from '@/lib/issues'

describe('write', () => {
  it('keeps the error of a failed write through the reload', async () => {
    let error = ''
    const reload = async () => {
      error = ''
    }
    const ok = await write(() => Promise.reject(new Error('has a live change')), reload, (m) => (error = m))
    expect(ok).toBe(false)
    expect(error).toBe('has a live change')
  })

  it('clears the error after a successful write', async () => {
    let error = 'earlier'
    const ok = await write(() => Promise.resolve({}), async () => {}, (m) => (error = m))
    expect(ok).toBe(true)
    expect(error).toBe('')
  })
})

describe('createIssue', () => {
  it('resolves to the number of the issue it created', async () => {
    let reloaded = false
    const number = await createIssue(
      async () => ({ number: 97 }),
      async () => {
        reloaded = true
      },
      () => {},
    )
    expect(number).toBe(97)
    expect(reloaded).toBe(true)
  })

  it('resolves to null and keeps the error when the write fails', async () => {
    let error = ''
    const number = await createIssue(
      () => Promise.reject(new Error('GitHub refused')),
      async () => {},
      (m) => (error = m),
    )
    expect(number).toBeNull()
    expect(error).toBe('GitHub refused')
  })
})
