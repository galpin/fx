import type { StoryDefault } from '@ladle/react'
import { useState } from 'react'
import { Button } from '@/components/ui/button'
import tokens from '@/styles/tokens.css?raw'

export default { title: 'Design language' } satisfies StoryDefault

const colours: [string, string][] = [
  ['background', 'App background'],
  ['foreground', 'Text, icons, progress'],
  ['card', 'Panels, reader, workspace'],
  ['popover', 'Raised: menus, selected rows'],
  ['muted', 'Hover, selection fill, rails'],
  ['muted-foreground', 'Secondary text'],
  ['border', 'Dividers'],
  ['input', 'Control outlines, floating surfaces'],
  ['primary', 'Primary action fill only'],
  ['ring', 'Focus ring'],
  ['signal', 'Needs you only, never text'],
  ['signal-soft', 'Needs-you badge fill'],
  ['working', 'An agent is working on it'],
  ['floor', 'The Agents floor'],
  ['code', 'Code blocks, terminal'],
  ['diff-add-foreground', 'Added lines'],
  ['diff-del-foreground', 'Removed lines'],
]

const values = (selector: string) => {
  const start = tokens.indexOf(`${selector} {`)
  if (start < 0) throw new Error(`tokens.css has no "${selector} {" block`)
  const block = tokens.slice(start, tokens.indexOf('}', start))
  return new Map([...block.matchAll(/--([\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]))
}
const latte = values(':root')
const mocha = new Map([...latte, ...values('.dark')])
const resolve = (theme: Map<string, string>, name: string): string => {
  const value = theme.get(name) ?? ''
  const ref = /^var\(--([\w-]+)\)$/.exec(value)
  return ref ? resolve(theme, ref[1]) : value
}

const Swatch = ({ value, label }: { value: string; label: string }) => (
  <span className="flex flex-col items-center gap-1">
    <span className="h-10 w-20 rounded-md border border-border" style={{ background: value }} />
    <span className="font-mono text-xs text-muted-foreground">{label}</span>
    <span className="font-mono text-xs">{value}</span>
  </span>
)

export const Colours = () => (
  <div className="flex flex-col gap-4">
    {colours.map(([name, use]) => (
      <div key={name} className="flex items-center gap-6">
        <span className="flex w-[240px] shrink-0 flex-col">
          <span className="font-mono text-xs">--{name}</span>
          <span className="text-[13px] text-muted-foreground">{use}</span>
        </span>
        <Swatch value={resolve(latte, name)} label="Latte" />
        <Swatch value={resolve(mocha, name)} label="Mocha" />
      </div>
    ))}
  </div>
)

const type: [string, string][] = [
  ['text-xl font-semibold', '20 · Page title'],
  ['text-base font-semibold', '16 · Panel title'],
  ['text-sm', '14 · Body'],
  ['text-[13px] font-semibold', '13 · Section heading'],
  ['text-[13px]', '13 · Dense UI, rows'],
  ['text-xs', '12 · Meta, counts, labels'],
  ['font-mono text-xs', '12 · JetBrains Mono: code, numbers, paths'],
]

export const Type = () => (
  <div className="flex flex-col gap-4">
    {type.map(([cls, use]) => (
      <div key={use} className="flex items-baseline gap-6">
        <span className="w-[320px] shrink-0 text-[13px] text-muted-foreground">{use}</span>
        <span className={cls}>Turns issues into shippable changes</span>
      </div>
    ))}
  </div>
)

export const Space = () => (
  <div className="flex flex-col gap-6">
    <div className="flex items-end gap-4">
      {[4, 8, 12, 16, 20, 24, 32, 40].map((px) => (
        <div key={px} className="flex flex-col items-center gap-2">
          <span className="bg-foreground" style={{ width: 16, height: px }} />
          <span className="font-mono text-xs text-muted-foreground">{px}</span>
        </div>
      ))}
    </div>
    <div className="flex items-end gap-4">
      {[6, 8, 12].map((r) => (
        <div key={r} className="flex flex-col items-center gap-2">
          <span className="size-16 border border-input bg-card" style={{ borderRadius: r }} />
          <span className="font-mono text-xs text-muted-foreground">radius {r}</span>
        </div>
      ))}
      <div className="flex flex-col items-center gap-2">
        <span className="size-16 rounded-lg bg-card shadow-[var(--shadow-lg)]" />
        <span className="font-mono text-xs text-muted-foreground">--shadow-lg</span>
      </div>
    </div>
  </div>
)

const steps: [string, string][] = [
  ['micro', '120ms · hover, press'],
  ['ui', '240ms · panels, rows, switches'],
  ['spatial', '360ms · workspace morph'],
  ['scene', '480ms · Issues ⇄ Agents'],
]

export const Motion = () => {
  const [on, setOn] = useState(false)
  return (
    <div className="flex flex-col gap-4">
      <Button className="w-fit" onClick={() => setOn(!on)}>
        Play
      </Button>
      {steps.map(([name, use]) => (
        <div key={name} className="flex items-center gap-6">
          <span className="w-[240px] shrink-0 text-[13px] text-muted-foreground">{use}</span>
          <span className="relative h-2 w-[320px] rounded-sm bg-muted">
            <span
              className={`t-${name === 'scene' ? 'spatial' : name} absolute top-0 size-2 rounded-full bg-foreground transition-[left]`}
              style={{ left: on ? 'calc(100% - 8px)' : 0, transitionDuration: `var(--dur-${name})` }}
            />
          </span>
        </div>
      ))}
      <div className="flex items-center gap-6">
        <span className="w-[240px] shrink-0 text-[13px] text-muted-foreground">Working sweep · loops</span>
        <span className="block h-[3px] w-[60px] overflow-hidden rounded-[2px]">
          <span className="sweep block h-[3px] w-full" />
        </span>
      </div>
    </div>
  )
}
