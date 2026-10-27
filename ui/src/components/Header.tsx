import { Activity as ActivityIcon, Moon, Plus, SquareTerminal, Sun } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { Button } from '@/components/ui/button'
import type { View } from '@/App'
import { repoUrl } from '@/lib/repo'

type Props = {
  repo: string
  view: View
  onView: (view: View) => void
  needsYou: number
  dark: boolean
  onTheme: () => void
  activityOpen: boolean
  unseen: number
  onActivity: () => void
  onAdd: () => void
  shellOpen: boolean
  shellUnseen: boolean
  onShell: () => void
}

export function Header({ repo, view, onView, needsYou, dark, onTheme, activityOpen, unseen, onActivity, onAdd, shellOpen, shellUnseen, onShell }: Props) {
  const [replay, setReplay] = useState(0)
  const mark = useRef<SVGSVGElement>(null)
  const url = repoUrl(repo)
  const play = () => {
    if (mark.current?.getAnimations({ subtree: true }).some((a) => a.playState === 'running')) return
    setReplay((n) => n + 1)
  }
  useEffect(() => {
    const id = setInterval(play, 40_000)
    return () => clearInterval(id)
  }, [])
  return (
    <header className="relative z-30 flex flex-wrap items-center gap-x-4 gap-y-3 border-b border-input bg-background px-5 py-4">
      <div onMouseEnter={play} className="flex items-center gap-2">
        <svg ref={mark} key={replay} width="24" height="24" viewBox="0 0 24 24" aria-hidden="true" className={replay ? 'mark mark-stir' : 'mark'}>
          <polygon points="12,3 19.8,7.5 12,12 4.2,7.5" />
          <polygon points="4.2,7.5 12,12 12,21 4.2,16.5" />
          <polygon points="12,12 19.8,7.5 19.8,16.5 12,21" />
        </svg>
        {url ? (
          <a
            href={url}
            target="_blank"
            rel="noopener noreferrer"
            aria-label={`Open ${repo} on GitHub`}
            className="rounded-md font-mono text-xs text-foreground outline-none hover:underline focus-visible:ring-3 focus-visible:ring-ring/50"
          >
            {repo}
          </a>
        ) : (
          <span className="font-mono text-xs">{repo}</span>
        )}
      </div>
      <div role="group" aria-label="View" className="seg flex rounded-md border border-input bg-muted p-[3px]">
        {(['issues', 'agents'] as const).map((v) => (
          <button
            key={v}
            type="button"
            aria-pressed={view === v}
            onClick={() => onView(v)}
            className={`t-micro flex min-h-9 items-center gap-2 rounded-sm px-4 text-sm font-medium transition-[background,color,box-shadow] ${
              view === v ? 'bg-card text-foreground shadow-sm' : 'text-muted-foreground'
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
      <div className="flex-1" />
      <div className="flex items-center gap-2">
        <Button variant="outline" size="icon-lg" onClick={onAdd} aria-label="Add" title="Add (N)" className="border-input bg-transparent">
          <Plus strokeWidth={2} />
        </Button>
        <Button
          variant="outline"
          size="icon-lg"
          onClick={onShell}
          aria-pressed={shellOpen}
          aria-label={shellUnseen ? 'Terminal, new output' : 'Terminal'}
          title="Terminal (Ctrl+`)"
          className={`relative ${shellOpen ? 'border-foreground bg-muted' : 'border-input bg-transparent'}`}
        >
          <SquareTerminal strokeWidth={2} />
          {shellUnseen && (
            <span
              aria-hidden="true"
              className="absolute -right-1 -top-1 box-border size-3 rounded-full bg-foreground shadow-[0_0_0_2px_var(--background)]"
            />
          )}
        </Button>
        <Button
          variant="outline"
          size="icon-lg"
          onClick={onTheme}
          aria-label={dark ? 'Switch to light theme' : 'Switch to dark theme'}
          title={dark ? 'Light theme' : 'Dark theme'}
          className="border-input bg-transparent"
        >
          {dark ? <Moon strokeWidth={2} /> : <Sun strokeWidth={2} />}
        </Button>
        <Button
          variant="outline"
          size="icon-lg"
          onClick={onActivity}
          aria-pressed={activityOpen}
          aria-label={unseen ? `Activity, ${unseen} new` : 'Activity'}
          title="Activity (A)"
          className={`relative ${activityOpen ? 'border-foreground bg-muted' : 'border-input bg-transparent'}`}
        >
          <ActivityIcon strokeWidth={2} />
          {unseen > 0 && (
            <span
              aria-hidden="true"
              className="absolute -right-1.5 -top-1.5 box-border flex h-4 min-w-4 items-center justify-center rounded-full bg-muted px-1 text-xs leading-4 tabular-nums shadow-[0_0_0_2px_var(--background)]"
            >
              {unseen}
            </span>
          )}
        </Button>
      </div>
    </header>
  )
}
