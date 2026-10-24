import { Activity as ActivityIcon, Moon, Sun } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { Button } from '@/components/ui/button'
import type { View } from '@/App'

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
}

export function Header({ repo, view, onView, needsYou, dark, onTheme, activityOpen, unseen, onActivity }: Props) {
  const [replay, setReplay] = useState(0)
  const mark = useRef<SVGSVGElement>(null)
  const play = () => {
    if (mark.current?.getAnimations({ subtree: true }).some((a) => a.playState === 'running')) return
    setReplay((n) => n + 1)
  }
  useEffect(() => {
    const id = setInterval(play, 40_000)
    return () => clearInterval(id)
  }, [])
  return (
    <header className="relative z-30 flex flex-wrap items-center gap-x-4 gap-y-3 border-b border-input bg-background px-6 py-4">
      <div onMouseEnter={play} className="flex items-center gap-2">
        <svg ref={mark} key={replay} width="24" height="24" viewBox="0 0 24 24" aria-hidden="true" className={replay ? 'mark-stir' : undefined}>
          <circle cx="7" cy="13" r="2.4" fill="var(--foreground)" />
          <circle cx="12" cy="8" r="1.6" fill="var(--foreground)" />
          <circle cx="16.5" cy="14" r="2" fill="var(--foreground)" />
          <circle cx="12" cy="17.5" r="1.2" fill="var(--foreground)" />
          <circle cx="19.5" cy="9" r="1.1" fill="var(--signal)" />
        </svg>
        <span className="font-mono text-xs">{repo}</span>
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
