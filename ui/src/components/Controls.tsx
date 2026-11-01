import { Activity as ActivityIcon, ExternalLink, Moon, SquareTerminal, Sun } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import type { View } from '@/App'
import { api } from '@/lib/api'
import { repoUrl } from '@/lib/repo'

export const group = 'flex items-center gap-0.5 rounded-md border border-input bg-card p-[3px] shadow-[var(--shadow-sm)]'
const tool = 't-micro relative flex size-[26px] items-center justify-center rounded-sm text-foreground transition-[background,box-shadow] hover:bg-muted [&_svg]:size-3.5'
const on = 'bg-muted shadow-[inset_0_0_0_1px_var(--input)]'

type ViewsProps = { repo: string; view: View; onView: (view: View) => void; needsYou: number; projectOpen: boolean; onProject: (open: boolean) => void }

export function Views({ repo, view, onView, needsYou, projectOpen, onProject }: ViewsProps) {
  return (
    <div className="absolute left-4 top-4 z-30 flex items-center gap-3">
      <Project repo={repo} open={projectOpen} setOpen={onProject} />
      <div role="group" aria-label="View" className={`seg ${group}`}>
        {(['issues', 'agents'] as const).map((v) => (
          <button
            key={v}
            type="button"
            aria-pressed={view === v}
            onClick={() => onView(v)}
            className={`t-micro flex h-[26px] items-center gap-2 rounded-sm px-2.5 text-[13px] font-medium transition-[background,color,box-shadow] ${
              view === v ? `${on} text-foreground` : 'text-muted-foreground hover:text-foreground'
            }`}
          >
            {v === 'issues' ? 'Issues' : 'Agents'}
            {v === 'agents' && needsYou > 0 && (
              <span
                aria-label={needsYou === 1 ? '1 change needs you' : `${needsYou} changes need you`}
                className="box-border flex h-[18px] min-w-[18px] items-center justify-center rounded-full bg-signal-soft px-[5px] text-xs text-foreground tabular-nums shadow-[inset_0_0_0_1px_var(--signal)]"
              >
                {needsYou}
              </span>
            )}
          </button>
        ))}
      </div>
    </div>
  )
}

type Place = { branch: string; path: string }

function Project({ repo, open, setOpen }: { repo: string; open: boolean; setOpen: (open: boolean) => void }) {
  const [replay, setReplay] = useState(0)
  const [place, setPlace] = useState<Place | null>(null)
  const mark = useRef<SVGSVGElement>(null)
  const box = useRef<HTMLDivElement>(null)
  const url = repoUrl(repo)
  const play = () => {
    if (mark.current?.getAnimations({ subtree: true }).some((a) => a.playState === 'running')) return
    setReplay((n) => n + 1)
  }
  useEffect(() => {
    const id = setInterval(play, 40_000)
    return () => clearInterval(id)
  }, [])
  useEffect(() => {
    if (!open) return
    api<Place>('project').then(setPlace, () => setPlace(null))
    const outside = (e: PointerEvent) => !box.current?.contains(e.target as Node) && setOpen(false)
    document.addEventListener('pointerdown', outside)
    return () => document.removeEventListener('pointerdown', outside)
  }, [open, setOpen])
  return (
    <div ref={box} className="relative">
      <button
        type="button"
        aria-label={repo || 'Project'}
        aria-haspopup="dialog"
        aria-expanded={open}
        onMouseEnter={play}
        onClick={() => setOpen(!open)}
        className={`t-micro flex size-8 items-center justify-center rounded-md transition-[background,box-shadow] ${open ? 'bg-background shadow-[inset_0_0_0_1px_var(--input)]' : ''}`}
      >
        <svg ref={mark} key={replay} width="24" height="24" viewBox="0 0 24 24" aria-hidden="true" className={replay ? 'mark mark-stir' : 'mark'}>
          <polygon points="12,3 19.8,7.5 12,12 4.2,7.5" />
          <polygon points="4.2,7.5 12,12 12,21 4.2,16.5" />
          <polygon points="12,12 19.8,7.5 19.8,16.5 12,21" />
        </svg>
      </button>
      {open && (
        <div role="dialog" aria-label="Project" className="absolute left-0 top-10 z-50 box-border flex w-[280px] flex-col gap-2.5 rounded-lg border border-input bg-card p-3 shadow-[var(--shadow-lg)]">
          <div className="flex flex-col gap-1 px-1 pt-1">
            <span className="break-all font-mono text-[13px] font-medium">{repo}</span>
            {place && <span className="break-all font-mono text-xs text-muted-foreground">{[place.branch, place.path].filter(Boolean).join(' · ')}</span>}
          </div>
          {url && (
            <>
              <div className="h-px bg-border" />
              <a
                href={url}
                target="_blank"
                rel="noopener noreferrer"
                aria-label={`Open ${repo} on GitHub`}
                className="t-micro flex h-8 items-center gap-2 rounded-sm px-2 text-[13px] text-foreground no-underline transition-[background] hover:bg-muted"
              >
                <ExternalLink size={14} strokeWidth={2} aria-hidden="true" />
                Open on GitHub
              </a>
            </>
          )}
        </div>
      )}
    </div>
  )
}

type ToolsProps = {
  dark: boolean
  onTheme: () => void
  activityOpen: boolean
  unseen: number
  onActivity: () => void
  shellOpen: boolean
  shellUnseen: boolean
  onShell: () => void
}

export function Tools({ dark, onTheme, activityOpen, unseen, onActivity, shellOpen, shellUnseen, onShell }: ToolsProps) {
  return (
    <div role="toolbar" aria-label="Tools" className={`absolute right-4 top-4 z-30 ${group}`}>
      <button
        type="button"
        onClick={onShell}
        aria-pressed={shellOpen}
        aria-label={shellUnseen ? 'Terminal, new output' : 'Terminal'}
        title="Terminal (Ctrl+`)"
        className={`${tool} ${shellOpen ? on : ''}`}
      >
        <SquareTerminal strokeWidth={2} />
        {shellUnseen && <span aria-hidden="true" className="absolute -right-0.5 -top-0.5 box-border size-2 rounded-full bg-foreground shadow-[0_0_0_2px_var(--card)]" />}
      </button>
      <button
        type="button"
        onClick={onActivity}
        aria-pressed={activityOpen}
        aria-label={unseen ? `Activity, ${unseen} new` : 'Activity'}
        title="Activity (A)"
        className={`${tool} ${activityOpen ? on : ''}`}
      >
        <ActivityIcon strokeWidth={2} />
        {unseen > 0 && (
          <span
            aria-hidden="true"
            className="absolute -right-1.5 -top-1.5 box-border flex h-4 min-w-4 items-center justify-center rounded-full bg-muted px-1 text-xs leading-4 tabular-nums shadow-[0_0_0_2px_var(--card)]"
          >
            {unseen}
          </span>
        )}
      </button>
      <span aria-hidden="true" className="mx-0.5 my-1.5 w-px self-stretch bg-border" />
      <button type="button" onClick={onTheme} aria-label={dark ? 'Switch to light theme' : 'Switch to dark theme'} title={dark ? 'Light theme' : 'Dark theme'} className={tool}>
        {dark ? <Moon strokeWidth={2} /> : <Sun strokeWidth={2} />}
      </button>
    </div>
  )
}

export function Scrim({ onClose }: { onClose: () => void }) {
  return <div aria-hidden="true" onPointerDown={onClose} className="fixed inset-0 z-40 bg-background/60" />
}
