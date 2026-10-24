import { useCallback, useEffect, useState } from 'react'
import { api } from '@/lib/api'

export type Comment = { author: { login: string }; body: string; createdAt: string }

export type Issue = {
  number: number
  title: string
  url: string
  body: string
  author: { login: string }
  createdAt: string
  comments: Comment[]
  labels: { name: string }[]
  standing: 'needs_you' | 'in_flight' | 'queued' | 'rest'
  phase: string | null
  live: boolean
}

export const inQueue = (i: Issue) => i.phase === 'queued' && !i.live
export const inBacklog = (i: Issue) => !inQueue(i) && !i.live

export function useIssues() {
  const [repo, setRepo] = useState('')
  const [issues, setIssues] = useState<Issue[]>([])
  const [error, setError] = useState('')
  const [loaded, setLoaded] = useState(false)
  const reload = useCallback(
    () =>
      api<{ repo: string; issues: Issue[] }>('issues')
        .then((r) => {
          setRepo(r.repo)
          setIssues(r.issues)
          setLoaded(true)
          setError('')
        })
        .catch((e: Error) => setError(e.message)),
    [],
  )
  useEffect(() => {
    reload()
  }, [reload])
  // Resolves with whether the write worked; the error line shows why it did not.
  const act = useCallback(
    async (path: string, method: string, body?: unknown) => {
      let ok = true
      try {
        await api(path, method, body)
        setError('')
      } catch (e) {
        setError((e as Error).message)
        ok = false
      }
      await reload()
      return ok
    },
    [reload],
  )
  return { repo, issues, loaded, error, reload, act }
}

export function ago(iso: string): string {
  const seconds = Math.max(0, (Date.now() - Date.parse(iso)) / 1000)
  const steps: [number, string][] = [
    [60, 's'],
    [60, 'm'],
    [24, 'h'],
    [7, 'd'],
    [52, 'w'],
    [Infinity, 'y'],
  ]
  let value = seconds
  for (const [size, unit] of steps) {
    if (value < size) return `${Math.floor(value)}${unit}`
    value /= size
  }
  return ''
}
