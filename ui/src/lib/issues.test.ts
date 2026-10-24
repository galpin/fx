import { describe, expect, it } from 'vitest'
import { write } from '@/lib/issues'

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
