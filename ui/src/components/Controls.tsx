import { Activity as ActivityIcon, ExternalLink, Moon, Plus, SquareTerminal, Sun } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import type { View } from '@/App'
import { api } from '@/lib/api'
import { repoUrl } from '@/lib/repo'

export const group = 'flex items-center gap-0.5 rounded-md border border-input bg-card p-[3px] shadow-[var(--shadow-sm)]'
export const tool = 't-micro relative flex size-[26px] items-center justify-center rounded-sm text-foreground transition-[background,box-shadow] hover:bg-muted [&_svg]:size-3.5'
const on = 'bg-muted shadow-[inset_0_0_0_1px_var(--input)]'
const item = 't-micro flex h-8 w-full items-center gap-2 rounded-sm px-2 text-left text-[13px] text-foreground transition-[background] hover:bg-muted'
const key = 'font-mono text-xs text-muted-foreground'

export type Tools = {
  dark: boolean
  onTheme: () => void
  activityOpen: boolean
  unseen: number
  onActivity: () => void
  shellOpen: boolean
  shellUnseen: boolean
  onShell: () => void
}

type ViewsProps = { repo: string; view: View; onView: (view: View) => void; needsYou: number; projectOpen: boolean; onProject: (open: boolean) => void; onAdd: () => void; tools: Tools }

export function Views({ repo, view, onView, needsYou, projectOpen, onProject, onAdd, tools }: ViewsProps) {
  return (
    <div className="absolute left-4 top-4 z-30 flex items-center gap-3">
      <Project repo={repo} open={projectOpen} setOpen={onProject} tools={tools} />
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
      <div className={group}>
        <button type="button" onClick={onAdd} aria-label="Add" title="Add (N)" className={tool}>
          <Plus strokeWidth={2} aria-hidden="true" />
        </button>
      </div>
    </div>
  )
}

type Place = { branch: string; path: string }

function Project({ repo, open, setOpen, tools }: { repo: string; open: boolean; setOpen: (open: boolean) => void; tools: Tools }) {
  const [replay, setReplay] = useState(0)
  const [place, setPlace] = useState<Place | null>(null)
  const mark = useRef<SVGSVGElement>(null)
  const box = useRef<HTMLDivElement>(null)
  const url = repoUrl(repo)
  const act = (run: () => void) => () => {
    setOpen(false)
    run()
  }
  const play = () => {
    if (mark.current?.getAnimations({ subtree: true }).some((a) => a.playState === 'running')) return
    setReplay((n) => n + 1)
  }
  useEffect(() => {
    const id = setInterval(play, 40_000)
    return () => clearInterval(id)
  }, [])
  useEffect(() => {
    if (tools.unseen) play()
  }, [tools.unseen])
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
        aria-label={tools.unseen || tools.shellUnseen ? `${repo || 'Project'}, new activity` : repo || 'Project'}
        aria-haspopup="dialog"
        aria-expanded={open}
        onMouseEnter={play}
        onClick={() => setOpen(!open)}
        className={`t-micro relative flex size-8 items-center justify-center rounded-md transition-[background,box-shadow] ${open ? 'bg-background shadow-[inset_0_0_0_1px_var(--input)]' : ''}`}
      >
        <svg ref={mark} key={replay} width="24" height="24" viewBox="0 0 24 24" aria-hidden="true" className={replay ? 'mark mark-stir' : 'mark'}>
          <polygon points="12,3 19.8,7.5 12,12 4.2,7.5" />
          <polygon points="4.2,7.5 12,12 12,21 4.2,16.5" />
          <polygon points="12,12 19.8,7.5 19.8,16.5 12,21" />
        </svg>
        {(tools.unseen > 0 || tools.shellUnseen) && <span aria-hidden="true" className="absolute right-0.5 top-0.5 box-border size-2 rounded-full bg-foreground shadow-[0_0_0_2px_var(--background)]" />}
      </button>
      {open && (
        <div role="dialog" aria-label="Project" className="absolute left-0 top-10 z-50 box-border flex w-[280px] flex-col gap-2.5 rounded-lg border border-input bg-card p-3 shadow-[var(--shadow-lg)]">
          <div className="flex flex-col gap-1 px-1 pt-1">
            <span className="break-all font-mono text-[13px] font-medium">{repo}</span>
            {place && <span className="break-all font-mono text-xs text-muted-foreground">{[place.branch, place.path].filter(Boolean).join(' · ')}</span>}
          </div>
          <div className="h-px bg-border" />
          <div className="flex flex-col">
            <button type="button" aria-pressed={tools.shellOpen} onClick={act(tools.onShell)} className={item}>
              <SquareTerminal size={14} strokeWidth={2} aria-hidden="true" />
              <span className="flex-1">Terminal</span>
              {tools.shellUnseen && (
                <span className="size-2 rounded-full bg-foreground">
                  <span className="sr-only">new output</span>
                </span>
              )}
              <kbd className={key}>⌃`</kbd>
            </button>
            <button type="button" aria-pressed={tools.activityOpen} onClick={act(tools.onActivity)} className={item}>
              <ActivityIcon size={14} strokeWidth={2} aria-hidden="true" />
              <span className="flex-1">Activity</span>
              {tools.unseen > 0 && (
                <span className="rounded-full bg-muted px-1.5 text-xs tabular-nums">
                  {tools.unseen}
                  <span className="sr-only"> new</span>
                </span>
              )}
              <kbd className={key}>A</kbd>
            </button>
            <button type="button" onClick={tools.onTheme} className={item}>
              {tools.dark ? <Sun size={14} strokeWidth={2} aria-hidden="true" /> : <Moon size={14} strokeWidth={2} aria-hidden="true" />}
              <span className="flex-1">{tools.dark ? 'Light theme' : 'Dark theme'}</span>
            </button>
          </div>
          {url && (
            <>
              <div className="h-px bg-border" />
              <a href={url} target="_blank" rel="noopener noreferrer" aria-label={`Open ${repo} on GitHub`} className={`${item} no-underline`}>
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

export function Scrim({ onClose, className = '' }: { onClose?: () => void; className?: string }) {
  return <div aria-hidden="true" onPointerDown={onClose} className={`fixed inset-0 z-40 bg-[var(--scrim)] ${className}`} />
}

export const dialogBox = 'pointer-events-auto h-full max-h-[860px] w-full max-w-[1280px] overflow-hidden rounded-lg border border-input bg-card shadow-[var(--shadow-lg)]'


export function Dialog({ hidden, onClose, children }: { hidden?: boolean; onClose?: () => void; children: React.ReactNode }) {
  return (
    <div hidden={hidden}>
      <Scrim onClose={onClose} className="fade-in" />
      <div className="pointer-events-none fixed inset-0 z-50 flex items-center justify-center p-16">
        <div className={`dialog-in ${dialogBox}`}>{children}</div>
      </div>
    </div>
  )
}
