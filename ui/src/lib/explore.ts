import { useCallback, useEffect, useState } from 'react'
import { api } from '@/lib/api'

export type Action = {
  tool: 'add_issue' | 'remove_issue' | 'move_issue' | 'edit_issue' | 'set_outline' | 'set_title'
  id?: string
  as?: string
  title?: string
  position?: number | null
}

export type Message = { from: 'you' | 'explorer' | 'factory'; text: string; actions?: Action[]; refused?: string[] }

export type Draft = { id: string; title: string; summary?: string; note: string | null }

export type Filed = { id: string; number: number; title: string; state: string; readOnly: boolean; edited: boolean; removed: boolean }

export type Explore = {
  key: string | null
  number: number | null
  title: string
  busy: boolean
  activity: string | null
  model: string
  usd: number
  messages: Message[]
  outline: { outcome: string; decided: string[] }
  next: Draft[]
  later: Draft[]
  filed: Filed[]
}

export type Summary = { key: string; number: number | null; title: string; busy: boolean; drafts: number; usd: number }

export function useSessions() {
  const [sessions, setSessions] = useState<Summary[]>([])
  const reload = useCallback(() => api<Summary[]>('explore').then(setSessions, () => {}), [])
  useEffect(() => {
    reload()
  }, [reload])
  return { sessions, reload }
}

export type Line = { mark: '+' | '−' | '↓' | '✎'; title: string; detail?: string }

const ordinal = new Intl.PluralRules('en', { type: 'ordinal' })
const suffix = { one: 'st', two: 'nd', few: 'rd', other: 'th', zero: 'th', many: 'th' }
const names = ['first', 'second', 'third', 'fourth', 'fifth', 'sixth', 'seventh', 'eighth', 'ninth', 'tenth']

const nth = (n: number) => names[n - 1] ?? `${n}${suffix[ordinal.select(n)]}`

// Remove and move name only an id, so titles come from the earlier actions that gave it one.
export function lines(messages: Message[]): Line[][] {
  const titles = new Map<string, string>()
  return messages.map((message) =>
    (message.actions ?? []).flatMap((a): Line[] => {
      const id = a.id ?? ''
      switch (a.tool) {
        case 'add_issue':
          titles.set(id, a.title ?? id)
          return [{ mark: '+', title: a.title ?? id }]
        case 'remove_issue':
          return [{ mark: '−', title: titles.get(id) ?? id }]
        case 'move_issue': {
          const title = titles.get(id) ?? id
          if (a.as) titles.set(a.as, title)
          const now = a.position == null ? 'now last' : `now ${nth(a.position + 1)}`
          return [{ mark: '↓', title, detail: now }]
        }
        case 'edit_issue':
          if (a.title) titles.set(id, a.title)
          return [{ mark: '✎', title: titles.get(id) ?? id }]
        default:
          return []
      }
    }),
  )
}

export function lastChanged(messages: Message[]): string | null {
  for (const message of [...messages].reverse()) {
    const touched = (message.actions ?? []).filter((a) => a.tool === 'add_issue' || a.tool === 'move_issue' || a.tool === 'edit_issue')
    const last = touched[touched.length - 1]
    if (last) return last.as ?? last.id ?? null
  }
  return null
}
