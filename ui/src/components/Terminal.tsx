import { useEffect, useRef, useState } from 'react'
import { api } from '@/lib/api'

type Transcript = { name: string; text: string }

export function Terminal({ number, version, running }: { number: number; version: number; running: boolean }) {
  const [transcripts, setTranscripts] = useState<Transcript[]>([])
  const endRef = useRef<HTMLDivElement>(null)
  useEffect(() => {
    const load = () =>
      api<{ transcripts: Transcript[] }>(`runs/${number}/transcript`)
        .then((r) => setTranscripts((old) => (JSON.stringify(old) === JSON.stringify(r.transcripts) ? old : r.transcripts)))
        .catch(() => {})
    load()
    // A bot writes for minutes between events, so the open attempt is followed by polling.
    const timer = running ? setInterval(load, 3000) : undefined
    return () => clearInterval(timer)
  }, [number, version, running])
  useEffect(() => {
    // Not returned: scrollIntoView yields a promise in new browsers, which React would call as a cleanup.
    endRef.current?.scrollIntoView({ block: 'end' })
  }, [transcripts])
  return (
    <div role="log" aria-label="Transcript" className="flex min-h-0 flex-1 flex-col bg-code text-code-foreground">
      <div className="flex-1 overflow-auto px-4 py-3 font-mono text-xs leading-[1.8]">
        {transcripts.map((t) => (
          <section key={t.name} aria-label={t.name}>
            <div className="mt-2 text-muted-foreground">· {t.name}</div>
            <pre className="m-0 whitespace-pre-wrap break-words font-mono">{t.text}</pre>
          </section>
        ))}
        {transcripts.length === 0 && <p className="m-0 text-muted-foreground">No transcript yet.</p>}
        <div ref={endRef} />
      </div>
    </div>
  )
}
