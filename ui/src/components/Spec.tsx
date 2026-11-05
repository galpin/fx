import { Pause, Play, Square } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { Markdown } from '@/components/Markdown'
import { api } from '@/lib/api'
import { useReadAloud } from '@/lib/speech'

type File = { path: string; text: string }

const speeds = [0.75, 1, 1.25, 1.5, 2]

const order = (path: string) => ['proposal.md', 'design.md', 'tasks.md'].indexOf(path) + 1 || 9

const tool = 'inline-flex size-7 items-center justify-center rounded-md text-muted-foreground transition-[background] hover:bg-muted hover:text-foreground disabled:pointer-events-none disabled:opacity-50 [&_svg]:size-3.5'

export function tasks(text: string): string {
  const boxes = [...text.matchAll(/^\s*(?:[-*+]|\d+\.) \[(x| )\]/gim)]
  const done = boxes.filter((m) => m[1].toLowerCase() === 'x').length
  return boxes.length ? `${done}/${boxes.length}` : ''
}

export function Spec({ number, version }: { number: number; version: number }) {
  const [files, setFiles] = useState<File[]>([])
  const [picked, setPicked] = useState<string | null>(null)
  useEffect(() => {
    api<{ files: File[] }>(`runs/${number}/spec`)
      .then((r) => setFiles(r.files.slice().sort((a, b) => order(a.path) - order(b.path) || a.path.localeCompare(b.path))))
      .catch(() => {})
  }, [number, version])
  const file = files.find((f) => f.path === picked) ?? files[0]
  const body = useRef<HTMLDivElement>(null)
  const aloud = useReadAloud(body, `${file?.path}\n${file?.text}`)
  return (
    <div className="@container flex min-h-0 flex-1 flex-col">
      <div className="flex min-h-0 flex-1 flex-col @xl:flex-row">
        <nav aria-label="Change documents" className="flex min-h-0 min-w-0 flex-[1_1_220px] flex-col overflow-auto border-b border-border py-2 @xl:max-w-[260px] @xl:border-r @xl:border-b-0">
          {files.map((f) => (
            <button
              key={f.path}
              type="button"
              onClick={() => setPicked(f.path)}
              aria-current={f === file}
              className={`t-micro flex min-h-9 items-center justify-between gap-2 border-l-[3px] pl-[13px] pr-4 text-left transition-[background] hover:bg-muted ${
                f === file ? 'border-foreground bg-popover' : 'border-transparent'
              }`}
            >
              <span className="truncate font-mono text-xs">{f.path}</span>
              <span className="text-xs text-muted-foreground tabular-nums">{f.path === 'tasks.md' ? tasks(f.text) : ''}</span>
            </button>
          ))}
          {files.length === 0 && <p className="m-0 px-4 py-2 text-[13px] text-muted-foreground">No proposal yet.</p>}
        </nav>
        <div className="flex min-h-0 min-w-0 flex-[999_1_380px] flex-col overflow-auto bg-popover">
          {file && (
            <>
              <div className="sticky top-0 z-[1] flex items-center justify-between gap-2 border-b border-border bg-popover px-4 py-1.5 font-mono text-xs text-muted-foreground">
                <span className="truncate">{file.path}</span>
                <div className="flex shrink-0 items-center gap-1">
                  <select
                    value={aloud.rate}
                    onChange={(e) => aloud.setRate(Number(e.target.value))}
                    disabled={!aloud.supported}
                    aria-label="Speed"
                    title="Speed"
                    className="h-7 rounded-md bg-transparent px-1 text-xs text-muted-foreground hover:bg-muted hover:text-foreground disabled:pointer-events-none disabled:opacity-50"
                  >
                    {speeds.map((s) => (
                      <option key={s} value={s}>
                        {s}×
                      </option>
                    ))}
                  </select>
                  {aloud.state === 'idle' ? (
                    <button type="button" onClick={aloud.read} disabled={!aloud.supported} aria-label="Read aloud" title="Read aloud" className={tool}>
                      <Play />
                    </button>
                  ) : (
                    <>
                      <button
                        type="button"
                        onClick={aloud.state === 'paused' ? aloud.resume : aloud.pause}
                        aria-label={aloud.state === 'paused' ? 'Resume' : 'Pause'}
                        title={aloud.state === 'paused' ? 'Resume' : 'Pause'}
                        className={tool}
                      >
                        {aloud.state === 'paused' ? <Play /> : <Pause />}
                      </button>
                      <button type="button" onClick={aloud.stop} aria-label="Stop" title="Stop" className={tool}>
                        <Square />
                      </button>
                    </>
                  )}
                </div>
              </div>
              <Markdown ref={body} text={file.text} className="mx-auto w-full max-w-[680px] px-6 pb-10 pt-5 text-sm leading-[1.6]" />
            </>
          )}
        </div>
      </div>
    </div>
  )
}
