import { useEffect, useState } from 'react'
import { Markdown } from '@/components/Markdown'
import { api } from '@/lib/api'

type File = { path: string; text: string }

const order = (path: string) => ['proposal.md', 'design.md', 'tasks.md'].indexOf(path) + 1 || 9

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
              <div className="sticky top-0 z-[1] border-b border-border bg-popover px-4 py-3 font-mono text-xs text-muted-foreground">{file.path}</div>
              <Markdown text={file.text} className="mx-auto w-full max-w-[680px] px-6 pb-10 pt-5 text-sm leading-[1.6]" />
            </>
          )}
        </div>
      </div>
    </div>
  )
}
