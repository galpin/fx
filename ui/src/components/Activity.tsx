import { X } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { describe, type Event } from '@/lib/events'

type Props = {
  events: Event[]
  titles: Map<number, string>
  open: boolean
  onClose: () => void
}

const when = (at: number) => new Date(at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', hour12: false })

export function Activity({ events, titles, open, onClose }: Props) {
  return (
    <aside
      aria-label="Activity"
      inert={!open}
      className={`t-spatial absolute bottom-4 right-4 top-14 z-[25] box-border flex w-[340px] max-w-[calc(100%-32px)] min-h-0 flex-col rounded-lg border border-input bg-card shadow-[var(--shadow-lg)] transition-[transform,opacity,visibility] ${
        open ? '' : 'invisible translate-x-[calc(100%+16px)] opacity-0'
      }`}
    >
      <div className="flex h-12 shrink-0 items-center justify-between gap-2 border-b border-border pl-4 pr-2">
        <h2 className="m-0 text-base font-semibold">Activity</h2>
        <Button variant="outline" size="icon" aria-label="Close activity" title="Close (A)" onClick={onClose} className="border-input bg-transparent">
          <X strokeWidth={2} />
        </Button>
      </div>
      <ol aria-live="polite" className="m-0 flex-1 list-none overflow-y-auto px-2 pb-6 pt-1.5">
        {events.map((e, at) => {
          const { text, needsYou, merged } = describe(e)
          return (
            <li key={`${e.at}-${at}`} className="grid grid-cols-[36px_14px_minmax(0,1fr)] items-start gap-2 rounded-md px-3 py-2">
              <span className="pt-[3px] font-mono text-xs text-muted-foreground">{when(e.at)}</span>
              <span
                aria-hidden="true"
                className={`mt-1.5 box-border size-2 rounded-full border-[1.5px] ${
                  merged ? 'border-diff-add-foreground bg-diff-add-foreground' : needsYou ? 'border-signal bg-signal' : 'border-muted-foreground bg-muted-foreground'
                }`}
              />
              <span className="flex min-w-0 flex-col gap-0.5">
                <span className="text-[13px]">
                  <span className="font-mono text-xs">#{e.issue}</span> {text}
                </span>
                <span className="truncate text-xs text-muted-foreground">{titles.get(e.issue) ?? ''}</span>
              </span>
            </li>
          )
        })}
        {events.length === 0 && <li className="px-3 py-2 text-[13px] text-muted-foreground">Nothing yet.</li>}
      </ol>
    </aside>
  )
}
