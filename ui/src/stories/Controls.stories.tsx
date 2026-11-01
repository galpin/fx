import type { StoryDefault } from '@ladle/react'
import { Activity, Moon, Pencil, X } from 'lucide-react'
import { group } from '@/components/Controls'
import { Label } from '@/components/Label'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { run } from '@/lib/fixtures'
import { dot, type Run } from '@/lib/runs'

export default { title: 'Controls' } satisfies StoryDefault

export const Buttons = () => (
  <div className="flex flex-col gap-4">
    <div className="flex flex-wrap items-center gap-2">
      <Button className="px-3 text-sm">Queue</Button>
      <Button variant="outline" className="border-input bg-transparent px-3 text-sm">Cancel</Button>
      <Button variant="ghost" className="text-[13px] text-muted-foreground">Drop</Button>
      <Button className="px-3 text-sm" disabled>Saving…</Button>
    </div>
    <div className="flex flex-wrap items-center gap-2">
      <div role="group" aria-label="Tools" className={group}>
        <button type="button" aria-label="Activity" className="flex size-[26px] items-center justify-center rounded-sm bg-muted shadow-[inset_0_0_0_1px_var(--input)] [&_svg]:size-3.5"><Activity strokeWidth={2} /></button>
        <button type="button" aria-label="Dark theme" className="flex size-[26px] items-center justify-center rounded-sm [&_svg]:size-3.5"><Moon strokeWidth={2} /></button>
      </div>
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
