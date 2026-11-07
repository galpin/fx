import { useEffect, useRef, useState } from 'react'
import { token } from '@/lib/api'

export type Event = { at: number; issue: number; type: string } & Record<string, unknown>

const KEEP = 50

// The project's event stream: the last fifty on connect, then live. `onEvent` fires shortly
// after a burst of events, for refetching.
export function useEvents(onEvent: () => void) {
  const [events, setEvents] = useState<Event[]>([])
  const [unseen, setUnseen] = useState(0)
  const [open, setOpen] = useState(false)
  const openRef = useRef(open)
  openRef.current = open
  useEffect(() => {
    const source = new EventSource(`/api/events?t=${token()}`)
    let timer: number | undefined
    let history = true
    const settle = window.setTimeout(() => (history = false), 1000)
    source.onmessage = (m) => {
      const event = JSON.parse(m.data) as Event
      setEvents((all) => [event, ...all].slice(0, KEEP))
      if (history) return
      if (!openRef.current) setUnseen((n) => n + 1)
      clearTimeout(timer)
      timer = window.setTimeout(onEvent, 500)
    }
    return () => {
      source.close()
      clearTimeout(timer)
      clearTimeout(settle)
    }
  }, [onEvent])
  const toggle = () => {
    setOpen(!open)
    setUnseen(0)
  }
  return { events, unseen, open, toggle }
}

// One line per event, and whether it is a stop that needs the person.
export function describe(e: Event): { text: string; needsYou: boolean; merged: boolean } {
  const s = (k: string) => String(e[k] ?? '')
  const line = (text: string, needsYou = false, merged = false) => ({ text, needsYou, merged })
  switch (e.type) {
    case 'triaged':
      return line(`triaged: ${(e.verdict as { state?: string } | undefined)?.state?.replaceAll('_', ' ') ?? ''}`)
    case 'started':
      return line(e.yolo ? 'started (yolo)' : 'started')
    case 'proposed':
      return line(`proposal ready: ${s('summary')}`, true)
    case 'approved':
      return line(e.automatic ? 'approved automatically' : 'approved')
    case 'revised':
      return line('revision asked')
    case 'resumed':
      return line('resumed')
    case 'attempt_started':
      return line(`${s('stage')} started on ${s('model')}`)
    case 'attempt_ended':
      return line(`${s('stage')} ${s('outcome')}: ${s('summary')}`)
    case 'checked':
      return line(e.failed ? `check ${s('failed')} failed` : 'checks passed')
    case 'led': {
      const call = e.call as { tool: string; question?: { question: string } }
      return call.tool === 'ask_you' ? line(`has a question: ${call.question?.question ?? ''}`, true) : line(`lead: ${call.tool.replace('_', ' ')}`)
    }
    case 'answered':
      return line('you answered')
    case 'went_on':
      return line('went on')
    case 'messaged':
      return line('ready for review', true)
    case 'judged':
      return line(`judged: spec ${s('spec')}, human ${s('human')}`)
    case 'pull_opened':
      return line('pull request opened')
    case 'merged':
      return line('merged', false, true)
    case 'dropped':
      return line('dropped')
    case 'failed':
      return line(`failed: ${s('reason')}`, true)
    default:
      return line(e.type.replace('_', ' '))
  }
}
