import type { StoryDefault } from '@ladle/react'
import { Activity, Moon, Pencil, X } from 'lucide-react'
import { Label } from '@/components/Label'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { run } from '@/lib/fixtures'
import { dot, type Run } from '@/lib/runs'

export default { title: 'Controls' } satisfies StoryDefault

export const Buttons = () => (
  <div className="flex flex-col gap-4">
    <div className="flex flex-wrap items-center gap-2">
      <Button size="lg" className="px-4 text-sm">Queue</Button>
      <Button variant="outline" size="lg" className="border-input bg-transparent px-4 text-sm">Cancel</Button>
      <Button variant="ghost" className="text-[13px] text-muted-foreground">Drop</Button>
      <Button size="lg" className="px-4 text-sm" disabled>Saving…</Button>
    </div>
    <div className="flex flex-wrap items-center gap-2">
      <Button variant="outline" size="icon-lg" aria-label="Dark theme" className="border-input bg-transparent"><Moon strokeWidth={2} /></Button>
      <Button variant="outline" size="icon-lg" aria-label="Activity" className="border-input bg-transparent"><Activity strokeWidth={2} /></Button>
      <Button variant="ghost" size="icon" aria-label="Edit"><Pencil strokeWidth={2} /></Button>
      <Button variant="ghost" size="icon" aria-label="Close"><X strokeWidth={2} /></Button>
    </div>
  </div>
)

export const Labels = () => (
  <div className="flex flex-wrap gap-2">
    {['bug', 'enhancement', 'chore', 'good first issue', 'fx: needs info', 'p1', 'area: ui'].map((name) => (
      <Label key={name} name={name} />
    ))}
    <Badge variant="outline">outline badge</Badge>
  </div>
)

const states: [string, Partial<Run>][] = [
  ['Needs you', { stop: 'ask' }],
  ['Working', {}],
  ['Stopped', { driven: false }],
]

export const StatusDots = () => (
  <div className="flex flex-col gap-2">
    {states.map(([name, over]) => (
      <span key={name} className="flex items-center gap-2 text-[13px]">
        <span className={`size-2 rounded-full ${dot(run(1, over))}`} />
        {name}
      </span>
    ))}
  </div>
)
