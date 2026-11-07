import { useCallback, useEffect, useState } from 'react'
import { api } from '@/lib/api'
import type { Decision } from '@/lib/issues'

export const LANES = ['propose', 'build', 'check', 'review', 'merge'] as const
export type Lane = (typeof LANES)[number]
export type Stop = 'approve' | 'checkpoint' | 'ask' | 'merge'

export type Attempt = {
  attempt: number
  stage: string
  role: string
  model: string
  at: number
  outcome?: string
  summary?: string
  usd?: number
  secs?: number
}

export type Run = {
  number: number
  branch: string
  proposal: string | null
  summary: string
  pull: string | null
  step: string
  lane: Lane | null
  stop: Stop | null
  detail: unknown
  driven: boolean
  yolo: boolean
  decision: Decision | null
  attempts: Attempt[]
  usd: number
}

export const needsYou = (r: Run) => r.stop !== null
export const working = (r: Run) => r.driven && !needsYou(r) && r.step !== 'failed'
export const dot = (r: Run) => (needsYou(r) ? 'bg-signal' : working(r) ? 'bg-working' : 'bg-foreground')

const doing: Record<string, string> = {
  propose: 'proposing',
  build: 'building',
  step: 'building',
  lead: 'deciding',
  checks: 'checking',
  verify: 'verifying',
  review: 'reviewing',
  message: 'writing the message',
  merging: 'merging',
}

export function stateOf(r: Run): string {
  if (r.stop === 'merge') return r.driven ? 'waiting in a terminal' : 'Ready for review'
  if (r.step === 'failed') return 'Failed'
  if (r.stop) return 'Has a question'
  if (!r.driven) return 'Stopped'
  return doing[r.step] ?? r.step
}

export function useRuns() {
  const [state, setState] = useState({ limit: 0, running: 0, runs: [] as Run[], loaded: false, error: '' })
  const reload = useCallback(() => {
    api<{ limit: number; running: number; runs: Run[] }>('runs')
      .then((d) => setState({ ...d, loaded: true, error: '' }))
      .catch((e: Error) => setState((st) => ({ ...st, error: e.message })))
  }, [])
  useEffect(reload, [reload])
  return { ...state, reload }
}
