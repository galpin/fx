import { type RefObject, useCallback, useEffect, useRef, useState } from 'react'

export type ReadState = 'idle' | 'reading' | 'paused'

type Chunk = { node: Text; start: number }

export function spokenText(root: Node): { text: string; chunks: Chunk[] } {
  const chunks: Chunk[] = []
  let text = ''
  const walker = (root.ownerDocument ?? document).createTreeWalker(root, NodeFilter.SHOW_TEXT)
  for (let node = walker.nextNode() as Text | null; node; node = walker.nextNode() as Text | null) {
    if (!node.data.trim()) continue
    if (chunks.length) text += ' '
    chunks.push({ node, start: text.length })
    text += node.data
  }
  return { text, chunks }
}

export function wordAt(chunks: Chunk[], index: number): Range | null {
  const chunk = chunks.filter((c) => c.start <= index).at(-1)
  if (!chunk) return null
  const offset = index - chunk.start
  const { data } = chunk.node
  if (offset >= data.length || /\s/.test(data[offset])) return null
  const end = data.slice(offset).search(/\s/)
  const range = document.createRange()
  range.setStart(chunk.node, offset)
  range.setEnd(chunk.node, end < 0 ? data.length : offset + end)
  return range
}

const supported = () => typeof window !== 'undefined' && 'speechSynthesis' in window && 'SpeechSynthesisUtterance' in window

const mark = (range: Range | null) => {
  if (typeof CSS === 'undefined' || !CSS.highlights) return
  if (range) CSS.highlights.set('speaking', new Highlight(range))
  else CSS.highlights.delete('speaking')
}

export function useReadAloud(ref: RefObject<HTMLElement | null>, key: string) {
  const [state, setState] = useState<ReadState>('idle')
  const [rate, setRate] = useState(1)
  const utterance = useRef<SpeechSynthesisUtterance | null>(null)
  const spokenTo = useRef(0)

  const stop = useCallback(() => {
    const current = utterance.current
    if (!current) return
    current.onboundary = current.onend = current.onerror = null
    utterance.current = null
    window.speechSynthesis.cancel()
    window.speechSynthesis.resume()
    mark(null)
    setState('idle')
  }, [])

  useEffect(() => stop, [key, stop])

  const speak = (from: number, speed: number) => {
    if (!ref.current) return
    stop()
    spokenTo.current = from
    const { text, chunks } = spokenText(ref.current)
    const next = new SpeechSynthesisUtterance(text.slice(from))
    next.rate = speed
    next.onboundary = (e) => {
      spokenTo.current = from + e.charIndex
      mark(wordAt(chunks, spokenTo.current))
    }
    next.onend = next.onerror = stop
    utterance.current = next
    window.speechSynthesis.speak(next)
    setState('reading')
  }

  const read = () => speak(0, rate)

  const changeRate = (next: number) => {
    setRate(next)
    if (utterance.current) speak(spokenTo.current, next)
  }

  const pause = () => {
    window.speechSynthesis.pause()
    setState('paused')
  }

  const resume = () => {
    window.speechSynthesis.resume()
    setState('reading')
  }

  return { state, rate, setRate: changeRate, supported: supported(), read, pause, resume, stop }
}
