import { useCallback, useEffect, useState } from 'react'
import { api } from '@/lib/api'

export type Comment = { author: { login: string }; body: string; createdAt: string }

export type Question = { question: string; options: string[]; recommended: string | null }

export type SubIssue = {
  number: number
  title: string
  state: 'merged' | 'running' | 'queued' | 'waiting'
  phase: string | null
}

export type Later = { title: string; note: string | null }

export type Parent = {
  subIssues: SubIssue[]
  later: Later[]
  outline: { outcome: string; decided: string[] }
  status: string
  usd: number
}

export type Decision = {
  spec: 'yes' | 'no'
  spec_reason: string
  human: 'none' | 'merge' | 'full'
  human_reason: string
  floors: string[]
}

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
  yolo: boolean
  decision: Decision | null
  questions: Question[]
  parent?: Parent
  partOf?: number
}

export const inQueue = (i: Issue) => i.phase === 'queued' && !i.live

// Resolves with whether the write worked. The reload clears the error, so a failure is set after it.
export async function write(
  send: () => Promise<unknown>,
  reload: () => Promise<unknown>,
  setError: (message: string) => void,
): Promise<boolean> {
  let failure = ''
  try {
    await send()
  } catch (e) {
    failure = (e as Error).message
  }
  await reload()
  setError(failure)
  return !failure
}

export async function createIssue(
  send: () => Promise<{ number: number }>,
  reload: () => Promise<unknown>,
  setError: (message: string) => void,
): Promise<number | null> {
  let number: number | null = null
  const ok = await write(
    async () => {
      number = (await send()).number
    },
    reload,
    setError,
  )
  return ok ? number : null
}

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
  const act = useCallback(
    (path: string, method: string, body?: unknown) =>
      write(() => api(path, method, body), reload, setError),
    [reload],
  )
  const create = useCallback(
    (fields: { title: string; body: string }) =>
      createIssue(() => api<{ number: number }>('issues', 'POST', fields), reload, setError),
    [reload],
  )
  const begin = useCallback(async (idea?: string) => {
    let key: string | null = null
    await write(
      async () => {
        key = (await api<{ key: string }>('explore', 'POST', { idea })).key
      },
      reload,
      setError,
    )
    return key
  }, [reload])
  return { repo, issues, loaded, error, reload, act, create, begin }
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
