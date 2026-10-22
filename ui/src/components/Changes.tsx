import parseDiff from 'parse-diff'
import { useEffect, useState } from 'react'
import { api } from '@/lib/api'

export type Summary = { files: number; adds: number; dels: number }

export function summarise(files: parseDiff.File[]): Summary {
  return {
    files: files.length,
    adds: files.reduce((n, f) => n + f.additions, 0),
    dels: files.reduce((n, f) => n + f.deletions, 0),
  }
}

const pathOf = (f: parseDiff.File) => (f.to === '/dev/null' ? f.from : f.to) ?? ''

export function useDiff(number: number, version: number, running: boolean) {
  const [diff, setDiff] = useState({ files: [] as parseDiff.File[], recent: null as string | null })
  useEffect(() => {
    const load = () =>
      api<{ diff: string; recent: string | null }>(`runs/${number}/diff`)
        .then((r) => setDiff({ files: parseDiff(r.diff), recent: r.recent }))
        .catch(() => {})
    load()
    // A bot edits for minutes between events, so a driven run is polled.
    const timer = running ? setInterval(load, 3000) : undefined
    return () => clearInterval(timer)
  }, [number, version, running])
  return diff
}

const letter = (f: parseDiff.File) => (f.new ? 'A' : f.deleted ? 'D' : f.from !== f.to ? 'R' : 'M')

export function Changes({ files, recent }: { files: parseDiff.File[]; recent: string | null }) {
  const [picked, setPicked] = useState<string | null>(null)
  const [follow, setFollow] = useState(true)
  const shown = (follow ? recent : picked) ?? pathOf(files[0])
  const file = files.find((f) => pathOf(f) === shown)
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex min-h-11 items-center justify-end border-b border-border px-4">
        <button type="button" role="switch" aria-checked={follow} onClick={() => setFollow(!follow)} className="flex min-h-8 items-center gap-2 text-[13px] text-muted-foreground">
          <span aria-hidden="true" className={`t-ui relative h-4 w-[26px] rounded-full transition-[background] ${follow ? 'bg-foreground' : 'bg-input'}`}>
            <span className={`t-ui absolute left-[3px] top-[3px] size-2.5 rounded-full bg-card transition-transform ${follow ? 'translate-x-[10px]' : ''}`} />
          </span>
          Follow agent
        </button>
      </div>
      <div className="flex min-h-0 flex-1 flex-wrap">
        <nav aria-label="Changed files" className="flex min-w-0 max-w-[260px] flex-[1_1_220px] flex-col overflow-auto border-r border-border py-2">
          {files.map((f) => {
            const path = pathOf(f)
            const slash = path.lastIndexOf('/')
            return (
              <button
                key={path}
                type="button"
                onClick={() => {
                  setFollow(false)
                  setPicked(path)
                }}
                aria-current={path === shown}
                className={`t-micro grid grid-cols-[16px_minmax(0,1fr)_auto] items-center gap-2 border-l-[3px] py-2 pl-[11px] pr-3.5 text-left transition-[background] hover:bg-muted ${
                  path === shown ? 'border-foreground bg-popover' : 'border-transparent'
                }`}
              >
                <span className="font-mono text-xs text-muted-foreground">{letter(f)}</span>
                <span className="flex min-w-0 flex-col">
                  <span className="truncate font-mono text-xs">{path.slice(slash + 1)}</span>
                  <span className="truncate font-mono text-xs text-muted-foreground">{slash >= 0 ? path.slice(0, slash) : ''}</span>
                </span>
                <span className="whitespace-nowrap font-mono text-xs tabular-nums">
                  <span className="text-diff-add-foreground">+{f.additions}</span> <span className="text-diff-del-foreground">−{f.deletions}</span>
                </span>
              </button>
            )
          })}
          {files.length === 0 && <p className="m-0 px-4 py-2 text-[13px] text-muted-foreground">Nothing changed yet.</p>}
        </nav>
        <div className="flex min-w-0 flex-[999_1_380px] flex-col overflow-auto bg-popover">
          {file && (
            <>
              <div className="sticky top-0 z-[1] border-b border-border bg-popover px-4 py-3 font-mono text-xs text-muted-foreground">{shown}</div>
              <div className="overflow-x-auto pb-6">
                {file.chunks.map((chunk) => (
                  <div key={chunk.content}>
                    <div className="whitespace-pre bg-muted px-4 py-1.5 font-mono text-xs text-muted-foreground">{chunk.content}</div>
                    {chunk.changes
                      .filter((line) => !line.content.startsWith('\\'))
                      .map((line, i) => (
                        <div
                          key={i}
                          className={`grid grid-cols-[40px_40px_18px_minmax(max-content,1fr)] font-mono text-xs leading-[1.75] ${
                            line.type === 'add' ? 'bg-diff-add' : line.type === 'del' ? 'bg-diff-del' : ''
                          }`}
                        >
                          <span className="select-none pr-2 text-right text-muted-foreground">{line.type === 'normal' ? line.ln1 : line.type === 'del' ? line.ln : ''}</span>
                          <span className="select-none pr-2 text-right text-muted-foreground">{line.type === 'normal' ? line.ln2 : line.type === 'add' ? line.ln : ''}</span>
                          <span className={`select-none ${line.type === 'add' ? 'text-diff-add-foreground' : line.type === 'del' ? 'text-diff-del-foreground' : ''}`}>
                            {line.type === 'add' ? '+' : line.type === 'del' ? '−' : ''}
                          </span>
                          <span className="whitespace-pre pr-6">{line.content.slice(1)}</span>
                        </div>
                      ))}
                  </div>
                ))}
              </div>
            </>
          )}
        </div>
      </div>
    </div>
  )
}
