import { LayoutGrid, Pyramid } from 'lucide-react'
import { useEffect, useRef, useState, type ReactNode } from 'react'
import { Floor } from '@/components/Floor'
import { group } from '@/components/Controls'
import { Button } from '@/components/ui/button'
import type { Issue } from '@/lib/issues'
import type { Run } from '@/lib/runs'

type Props = {
  runs: Run[]
  queue: Issue[]
  titles: Map<number, string>
  selected: number | null
  active: boolean
  cat: boolean
  onCat: () => void
  onSelect: (n: number | null) => void
  empty: boolean
  onOpenIssues: () => void
  menuOpen: boolean
  panel: ReactNode
}

export function Agents({ runs, queue, titles, selected, active, cat, onCat, onSelect, empty, onOpenIssues, menuOpen, panel }: Props) {
  const [choice, setChoice] = useState<boolean | null>(null)
  const overhead = choice ?? runs.length > 12
  const busy = useRef(false)
  const afterLeave = busy.current
  useEffect(() => {
    busy.current = runs.length > 0
  })
  return (
    <>
      <Floor runs={runs} queue={queue} titles={titles} selected={selected} overhead={overhead} active={active} cat={cat} onCat={onCat} onSelect={onSelect} />
      {empty && !cat && <EmptyFloor afterLeave={afterLeave} onOpenIssues={onOpenIssues} />}
      <div role="group" aria-label="Camera" className={`seg absolute bottom-4 left-4 ${group}`}>
        {[
          { over: false, label: 'Angled view', icon: <Pyramid size={14} strokeWidth={2} aria-hidden="true" /> },
          { over: true, label: 'Overhead view', icon: <LayoutGrid size={14} strokeWidth={2} aria-hidden="true" /> },
        ].map((v) => (
          <button
            key={v.label}
            type="button"
            aria-label={v.label}
            title={v.label}
            aria-pressed={overhead === v.over}
            onClick={() => setChoice(v.over)}
            className={`t-micro flex size-[26px] items-center justify-center rounded-sm transition-[background,color,box-shadow] ${
              overhead === v.over ? 'bg-muted text-foreground shadow-[inset_0_0_0_1px_var(--input)]' : 'text-muted-foreground hover:text-foreground'
            }`}
          >
            {v.icon}
          </button>
        ))}
      </div>
      <nav
        aria-label="Running and queue"
        inert={menuOpen}
        className={`t-ui absolute left-4 top-16 box-border flex max-h-[calc(100%-120px)] w-[320px] max-w-[calc(100%-32px)] flex-col gap-2 overflow-y-auto overflow-x-hidden rounded-lg border border-input bg-card p-3 shadow-[var(--shadow-sm)] transition-opacity ${menuOpen ? 'pointer-events-none opacity-0' : ''}`}
      >
        {panel}
      </nav>
    </>
  )
}

function EmptyFloor({ afterLeave, onOpenIssues }: { afterLeave: boolean; onOpenIssues: () => void }) {
  const [delayed] = useState(afterLeave)
  return (
    <div className={`${delayed ? 'after-leave ' : ''}pointer-events-none absolute inset-0 flex flex-col items-center justify-center gap-3`}>
      <p className="m-0 text-muted-foreground">Queue an issue to start an agent.</p>
      <Button variant="outline" onClick={onOpenIssues} className="pointer-events-auto">
        Go to Issues
      </Button>
    </div>
  )
}
