import { useEffect, useRef } from 'react'
import { drawCat, petCat, tint, underCat, type Cat, type CatColours, type P, type Proj, type Rgb } from '@/components/Cat'
import type { Issue } from '@/lib/issues'
import { LANES, needsYou, working, type Run } from '@/lib/runs'

export const HALF = LANES.length
export const DEPTH = 6
export const CAT_AT = { x: HALF - 0.9, z: DEPTH - 1 }
const BACK_ROW = 5.7
const CAT_CLEARANCE = 1.1
const FIT = HALF + 1.1
const TX = -0.55
const DECK_X = -HALF - 0.85
const LANDING = { x: -HALF + 0.3, z: 1.6 }
const PROGRESS = 0.35
export const ANGLED = 0.7
export const OVERHEAD = 1.22
const LABEL_TITLES_UP_TO = 5

const LANE_NAMES = LANES.map((l) => l[0].toUpperCase() + l.slice(1))
const laneX = (i: number) => -HALF + 1 + i * 2
const flowX = (lane: number, prog: number) => -HALF + (lane + prog) * 2

type Part = { x: number; y: number; px: number; py: number; vx: number; vy: number; a: number; r: number; sp: number }
type Swarm = {
  num: number
  title: string
  lane: number
  needs: boolean
  working: boolean
  note: string | null
  status: 'working' | 'leaving'
  x: number
  z: number
  row: number
  parts: Part[]
  burst: number
  leaveT: number
  spawn: { cx: number; cy: number; w: number; h: number } | null
}
type Card = { num: number; title: string }
type Arrival = { issue: Card; lane: number; needs: boolean; working: boolean; note: string | null; t: number }
type Colours = CatColours & { ink: Rgb; sig: Rgb; work: Rgb; panel: Rgb; bg: Rgb; raised: string }
type Cam = { tx: number; tz: number; pitch: number; dist: number; ax: number | null; ay: number | null }
type Geo = { W: number; H: number; F: number; defAx: number; defAy: number; sp: number; cp: number; cy: number; cz: number }
export type S = {
  swarms: Swarm[]
  queue: Card[]
  queued: number[]
  entering: Arrival | null
  cam: Cam
  preset: number
  t: number
  lastT: number
  hover: number | null
  selected: number | null
  colours: Colours | null
  dark: boolean
  reduced: boolean
  cat: Cat | null
  catPreview: boolean
  mouse: { x: number; y: number } | null
  catAt: { x: number; y: number; sc: number } | null
  band: number
}


function hex(value: string): Rgb {
  const v = value.trim().replace('#', '')
  const n = parseInt(v.length === 3 ? v.replace(/./g, '$&$&') : v, 16)
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255]
}

function colours(): Colours {
  const s = getComputedStyle(document.documentElement)
  const get = (name: string) => hex(s.getPropertyValue(name))
  return {
    ink: get('--foreground'),
    sig: get('--signal'),
    work: get('--working'),
    panel: get('--card'),
    bg: get('--background'),
    sub: get('--muted-foreground'),
    raised: s.getPropertyValue('--card').trim(),
    rainbow: ['red', 'peach', 'yellow', 'green', 'teal', 'blue', 'mauve'].map((c) => get(`--cat-${c}`)),
    pink: get('--cat-pink'),
  }
}

type Props = {
  runs: Run[]
  queue: Issue[]
  titles: Map<number, string>
  selected: number | null
  overhead: boolean
  active: boolean
  cat: boolean
  onCat: () => void
  onSelect: (n: number | null) => void
}

export function Floor({ runs, queue, titles, selected, overhead, active, cat, onCat, onSelect }: Props) {
  const canvasRef = useRef<HTMLCanvasElement>(null)
  const state = useRef<S>({
    swarms: [],
    queue: [],
    queued: [],
    entering: null,
    cam: { tx: TX, tz: DEPTH / 2, pitch: ANGLED, dist: 11, ax: null, ay: null },
    preset: ANGLED,
    t: 0,
    lastT: 0,
    hover: null,
    selected: null,
    colours: null,
    dark: false,
    reduced: matchMedia('(prefers-reduced-motion: reduce)').matches,
    cat: null,
    catPreview: false,
    mouse: null,
    catAt: null,
    band: 1.15,
  })
  const s = state.current
  useEffect(() => sync(s, runs, queue, titles, selected, overhead))
  s.catPreview = cat

  useEffect(() => {
    if (!active) return
    const canvas = canvasRef.current!
    let frame = 0
    const tick = (t: number) => {
      draw(canvas, s, t)
      frame = requestAnimationFrame(tick)
    }
    frame = requestAnimationFrame(tick)
    return () => cancelAnimationFrame(frame)
  }, [active, s])

  const at = (e: React.PointerEvent<HTMLCanvasElement> | React.MouseEvent<HTMLCanvasElement>) => {
    const G = geo(e.currentTarget, s.cam)
    return G ? hit(s, G, e.nativeEvent.offsetX, e.nativeEvent.offsetY) : null
  }
  return (
    <canvas
      ref={canvasRef}
      aria-hidden="true"
      className="absolute inset-0 h-full w-full"
      onPointerMove={(e) => {
        s.hover = at(e)
        s.mouse = { x: e.nativeEvent.offsetX, y: e.nativeEvent.offsetY }
        e.currentTarget.style.cursor = s.hover === null ? 'default' : 'pointer'
      }}
      onPointerLeave={(e) => {
        s.hover = null
        s.mouse = null
        e.currentTarget.style.cursor = 'default'
      }}
      onClick={(e) => {
        const hit = at(e)
        if (hit === null && underCat(s, e.nativeEvent.offsetX, e.nativeEvent.offsetY)) return petCat(s)
        if (hit === null && e.detail === 3) return onCat()
        onSelect(hit)
      }}
    />
  )
}

// Arrivals become swarms, through the card when the issue was queued; departures leave.
export function sync(s: S, runs: Run[], queue: Issue[], titles: Map<number, string>, selected: number | null, overhead: boolean) {
  s.selected = selected
  s.preset = overhead ? OVERHEAD : ANGLED
  const byNum = new Map(runs.map((r) => [r.number, r]))
  for (const run of runs) {
    if (s.entering?.issue.num === run.number) continue
    const lane = run.lane ? LANES.indexOf(run.lane) : 0
    const existing = s.swarms.find((w) => w.num === run.number && w.status !== 'leaving')
    if (existing) {
      existing.lane = lane
      existing.needs = needsYou(run)
      existing.working = working(run)
      existing.note = note(run)
      existing.title = titles.get(run.number) ?? existing.title
      continue
    }
    const issue = { num: run.number, title: titles.get(run.number) ?? run.branch }
    if (s.queued.includes(run.number) && !s.entering && !s.reduced) {
      s.entering = { issue, lane, needs: needsYou(run), working: working(run), note: note(run), t: 0 }
    } else {
      s.swarms.push(swarm(issue, lane, needsYou(run), working(run), note(run), null))
    }
  }
  for (const w of s.swarms) {
    if (!byNum.has(w.num) && w.status !== 'leaving') {
      w.status = 'leaving'
      w.leaveT = 0
    }
  }
  s.queue = queue.map((q) => ({ num: q.number, title: q.title }))
  // Remembered until the run shows up, since issues and runs refetch in either order.
  s.queued = [...new Set([...s.queue.map((q) => q.num), ...s.queued.filter((n) => !byNum.has(n))])]
}

// What the sub-label says under the number, when the swarm is not simply running.
const note = (run: Run) => (working(run) ? null : needsYou(run) ? 'needs you' : run.step === 'failed' ? 'failed' : 'stopped')

export function swarm(issue: Card, lane: number, needs: boolean, working: boolean, note: string | null, spawn: Swarm['spawn']): Swarm {
  return {
    num: issue.num,
    title: issue.title,
    lane,
    needs,
    working,
    note,
    status: 'working',
    x: spawn ? LANDING.x : flowX(lane, PROGRESS),
    z: spawn ? LANDING.z : 3.5,
    row: 0,
    parts: [],
    burst: 1,
    leaveT: 0,
    spawn,
  }
}

function geo(canvas: HTMLCanvasElement, c: Cam): Geo | null {
  return geoFor(canvas.offsetWidth, canvas.offsetHeight, c)
}

function geoFor(W: number, H: number, c: Cam): Geo | null {
  if (!W || !H) return null
  const sp = Math.sin(c.pitch)
  const cp = Math.cos(c.pitch)
  const fy = c.dist * sp
  const fz = DEPTH / 2 - c.dist * cp
  const raw = (x: number, y: number, z: number) => {
    const ry = y - fy
    const rz = z - fz
    const zc = rz * cp - ry * sp
    const yc = ry * cp + rz * sp
    return { x: x / zc, y: -yc / zc }
  }
  const nb = raw(FIT, 0, 0)
  const ft = raw(FIT, 0, DEPTH)
  const F = Math.min((0.72 * H) / (nb.y - ft.y), (0.9 * W) / (2 * Math.max(nb.x, ft.x)))
  const defAx = W * 0.5
  const defAy = H * 0.5 - (F * (nb.y + ft.y)) / 2
  if (c.ax === null || c.ay === null) {
    c.ax = defAx
    c.ay = defAy
  }
  return { W, H, F, defAx, defAy, sp, cp, cy: c.dist * sp, cz: c.tz - c.dist * cp }
}

function proj(c: Cam, G: Geo, x: number, z: number, y = 0): P {
  const rx = x - c.tx
  const ry = y - G.cy
  const rz = z - G.cz
  const zc = Math.max(0.5, rz * G.cp - ry * G.sp)
  const yc = ry * G.cp + rz * G.sp
  return { x: c.ax! + (rx / zc) * G.F, y: c.ay! - (yc / zc) * G.F, s: Math.max(0.35, Math.min(1.6, 8 / zc)) }
}

export function restingProjection(W: number, H: number, pitch: number): Proj {
  const c: Cam = { tx: TX, tz: DEPTH / 2, pitch, dist: 11, ax: null, ay: null }
  const G = geoFor(W, H, c)!
  return (x, z, y = 0) => proj(c, G, x, z, y)
}

function hit(s: S, G: Geo, x: number, y: number): number | null {
  let best: number | null = null
  let bd = 1e9
  for (const w of s.swarms) {
    if (w.status === 'leaving') continue
    const P = proj(s.cam, G, w.x, w.z, 0.32)
    const d = Math.hypot(x - P.x, (y - P.y) * 1.3)
    if (d < 48 * P.s + 14 && d < bd) {
      bd = d
      best = w.num
    }
  }
  return best
}

export function step(s: S, dt: number) {
  const sim = s.swarms
  for (let i = sim.length - 1; i >= 0; i--) {
    const w = sim[i]
    if (w.status === 'leaving') {
      w.leaveT += dt
      if (w.leaveT > 1.6) sim.splice(i, 1)
    }
  }
  let rows = 0
  let needRows = 0
  for (const w of sim) if (w.status !== 'leaving') w.row = w.needs ? needRows++ : rows++
  const needGap = Math.min(0.9, 2.7 / Math.max(1, needRows))
  s.band += (0.25 + Math.max(1, needRows) * needGap - s.band) * (s.reduced ? 1 : Math.min(1, dt * 1.6))
  const front = s.band + 0.95
  const maxRow = rows - 1
  const back = s.catPreview ? CAT_AT.z - CAT_CLEARANCE : BACK_ROW
  const gap = maxRow > 0 ? Math.min(1.25, Math.max(0, back - front) / maxRow) : 0
  for (const w of sim) {
    let tx: number
    let tz: number
    if (w.status === 'leaving') {
      tx = w.x + 6
      tz = w.z
    } else if (w.needs) {
      tx = flowX(w.lane, PROGRESS)
      tz = 0.55 + w.row * ((s.band - 0.25) / Math.max(1, needRows))
    } else {
      tx = flowX(w.lane, PROGRESS)
      tz = front + w.row * gap
    }
    const k = s.reduced ? 1 : Math.min(1, dt * (w.status === 'leaving' ? 1.2 : 1.6))
    w.x += (tx - w.x) * k
    w.z += (tz - w.z) * k
  }
}

function draw(canvas: HTMLCanvasElement, s: S, t: number) {
  const dt = s.lastT ? Math.min(0.05, (t - s.lastT) / 1000) : 0.016
  s.lastT = t
  s.t += dt
  step(s, dt)
  // The theme class flips outside this component's render, so the tokens are re-read here.
  const dark = document.documentElement.classList.contains('dark')
  if (!s.colours || dark !== s.dark) {
    s.colours = colours()
    s.dark = dark
  }
  const c = s.cam
  let G = geo(canvas, c)
  const cfg = s.colours
  if (!G) return
  const dpr = Math.min(2, window.devicePixelRatio || 1)
  const cw = Math.round(G.W * dpr)
  const ch = Math.round(G.H * dpr)
  if (canvas.width !== cw || canvas.height !== ch) {
    canvas.width = cw
    canvas.height = ch
  }
  const ctx = canvas.getContext('2d')!
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
  ctx.clearRect(0, 0, G.W, G.H)

  const want = { tx: TX, tz: DEPTH / 2, pitch: s.preset, ax: G.defAx, ay: G.defAy }
  const ck = s.reduced ? 1 : Math.min(1, dt * 3.2)
  c.tx += (want.tx - c.tx) * ck
  c.tz += (want.tz - c.tz) * ck
  c.pitch += (want.pitch - c.pitch) * ck
  c.ax! += (want.ax - c.ax!) * ck
  c.ay! += (want.ay - c.ay!) * ck
  G = geo(canvas, c)!

  const P = (x: number, z: number, y = 0) => proj(c, G, x, z, y)
  drawFloor(ctx, P, cfg, s.band)
  drawTrails(ctx, s, P, cfg)
  drawDeck(ctx, s, P, cfg, dt)
  drawCat(ctx, s, P, CAT_AT, cfg, G.W, G.H, dt)
  const order = s.swarms.slice().sort((p, q) => q.z - p.z)
  for (const w of order) drawSwarm(ctx, s, P, cfg, w, dt)
}

function drawFloor(ctx: CanvasRenderingContext2D, P: Proj, cfg: Colours, depth: number) {
  const quad = (x0: number, z0: number, x1: number, z1: number) => {
    const a = P(x0, z0)
    const b = P(x1, z0)
    const cc = P(x1, z1)
    const d = P(x0, z1)
    ctx.beginPath()
    ctx.moveTo(a.x, a.y)
    ctx.lineTo(b.x, b.y)
    ctx.lineTo(cc.x, cc.y)
    ctx.lineTo(d.x, d.y)
    ctx.closePath()
  }
  for (let i = 0; i < HALF; i++) {
    quad(-HALF + i * 2, 0, -HALF + i * 2 + 2, DEPTH)
    ctx.fillStyle = i % 2 === 0 ? tint(cfg.panel, 0.85) : tint(cfg.bg, 0.6)
    ctx.fill()
  }
  quad(-HALF, 0, HALF, depth)
  ctx.fillStyle = tint(cfg.sig, 0.08)
  ctx.fill()
  const e0 = P(-HALF, depth)
  const e1 = P(HALF, depth)
  ctx.strokeStyle = tint(cfg.sig, 0.45)
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(e0.x, e0.y)
  ctx.lineTo(e1.x, e1.y)
  ctx.stroke()
  const EXT = 6
  for (let z = 0; z <= DEPTH + EXT; z++) {
    const al = z <= DEPTH ? (z === 0 || z === DEPTH ? 0.18 : 0.06) : 0.06 * (1 - (z - DEPTH) / EXT)
    const q0 = P(-HALF, z)
    const q1 = P(HALF, z)
    ctx.strokeStyle = tint(cfg.ink, al)
    ctx.beginPath()
    ctx.moveTo(q0.x, q0.y)
    ctx.lineTo(q1.x, q1.y)
    ctx.stroke()
  }
  for (let i = 0; i <= HALF; i++) {
    const x = -HALF + i * 2
    const p0 = P(x, 0)
    const p1 = P(x, DEPTH)
    const edge = i === 0 || i === HALF
    ctx.strokeStyle = tint(cfg.ink, edge ? 0.18 : 0.1)
    ctx.setLineDash(edge ? [] : [3, 5])
    ctx.beginPath()
    ctx.moveTo(p0.x, p0.y)
    ctx.lineTo(p1.x, p1.y)
    ctx.stroke()
  }
  ctx.setLineDash([])
  for (let j = 0; j < HALF - 1; j++) {
    const bx = -HALF + (j + 1) * 2
    for (let k = 0; k < 3; k++) {
      const u = (k / 3 + j * 0.17) % 1
      const chv = P(bx - 0.35 + u * 0.7, 0.6 + ((k * 1.7 + j) % 5))
      ctx.fillStyle = tint(cfg.ink, 0.18 * Math.sin(u * Math.PI))
      ctx.beginPath()
      ctx.moveTo(chv.x + 5 * chv.s, chv.y)
      ctx.lineTo(chv.x - 2 * chv.s, chv.y - 3.5 * chv.s)
      ctx.lineTo(chv.x - 2 * chv.s, chv.y + 3.5 * chv.s)
      ctx.closePath()
      ctx.fill()
    }
  }
  ctx.textBaseline = 'alphabetic'
  ctx.textAlign = 'center'
  for (let k = 0; k < HALF; k++) {
    const lp = P(laneX(k), 0)
    ctx.fillStyle = tint(cfg.ink, 0.9)
    ctx.font = '500 13px "Instrument Sans", system-ui, sans-serif'
    ctx.fillText(LANE_NAMES[k], lp.x, lp.y + 22)
    ctx.fillStyle = tint(cfg.ink, 0.45)
    ctx.font = '10px "JetBrains Mono", ui-monospace, monospace'
    ctx.fillText(`0${k + 1}`, lp.x, lp.y + 37)
  }
  const mp = P(HALF, 0)
  ctx.textAlign = 'left'
  ctx.fillStyle = tint(cfg.ink, 0.45)
  ctx.font = '12px "Instrument Sans", system-ui, sans-serif'
  ctx.fillText('merged →', mp.x + 10, mp.y + 22)
  const rows: [number, string, boolean][] = [
    [0.55, 'Needs you', true],
    [depth + 0.95, 'Running', false],
  ]
  for (const [z, label, strong] of rows) {
    const rp = P(-HALF, z)
    const inside = rp.x < 110
    ctx.textAlign = inside ? 'left' : 'right'
    ctx.font = `${strong ? '500 ' : ''}12px "Instrument Sans", system-ui, sans-serif`
    ctx.fillStyle = strong ? tint(cfg.sig, 0.95) : tint(cfg.ink, 0.45)
    ctx.fillText(label, inside ? rp.x + 10 : rp.x - 14, rp.y + 4)
  }
}

function drawTrails(ctx: CanvasRenderingContext2D, s: S, P: Proj, cfg: Colours) {
  for (const w of s.swarms) {
    const fade = w.status === 'leaving' ? Math.max(0, 1 - w.leaveT / 0.8) : 1
    const dim = s.selected !== null && s.selected !== w.num ? 0.3 : 1
    const s0 = P(-HALF, w.z)
    const s1 = P(Math.min(w.x, HALF), w.z)
    const grad = ctx.createLinearGradient(s0.x, s0.y, s1.x, s1.y + 0.01)
    const col = w.needs ? cfg.sig : w.working ? cfg.work : cfg.ink
    grad.addColorStop(0, tint(col, 0))
    grad.addColorStop(1, tint(col, (w.needs ? 0.5 : 0.28) * fade * dim))
    ctx.strokeStyle = grad
    ctx.lineWidth = Math.max(1, 2.4 * s1.s)
    ctx.lineCap = 'round'
    ctx.beginPath()
    ctx.moveTo(s0.x, s0.y)
    ctx.lineTo(s1.x, s1.y)
    ctx.stroke()
    for (let b = 1; b < HALF; b++) {
      const bx = -HALF + b * 2
      if (w.x > bx) {
        const tk = P(bx, w.z)
        ctx.fillStyle = tint(col, 0.55 * fade * dim)
        ctx.beginPath()
        ctx.arc(tk.x, tk.y, Math.max(1.5, 2.6 * tk.s), 0, Math.PI * 2)
        ctx.fill()
      }
    }
  }
}

function drawSwarm(ctx: CanvasRenderingContext2D, s: S, P: Proj, cfg: Colours, w: Swarm, dt: number) {
  const C = P(w.x, w.z, 0.32)
  const F0 = P(w.x, w.z, 0)
  const sc = C.s
  const { working } = w
  const col = w.needs ? cfg.sig : working ? cfg.work : cfg.ink
  const focused = s.selected === w.num
  const dim = s.selected !== null && !focused ? 0.28 : 1
  const idle = !working && !w.needs
  const depthA = Math.min(1, 0.35 + 0.75 * sc) * dim
  const fade = w.status === 'leaving' ? Math.max(0, 1 - w.leaveT / 1.3) : 1

  ctx.fillStyle = tint(col, (working ? 0.16 : 0.07) * depthA * fade)
  ctx.beginPath()
  ctx.ellipse(F0.x, F0.y, 44 * sc, 12 * sc, 0, 0, Math.PI * 2)
  ctx.fill()
  if (s.hover === w.num || focused) {
    ctx.strokeStyle = tint(col, 0.5)
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.ellipse(F0.x, F0.y, 52 * sc, 15 * sc, 0, 0, Math.PI * 2)
    ctx.stroke()
  }

  const N = 42
  while (w.parts.length < N) {
    const sr = w.spawn
    const px = sr ? sr.cx + (Math.random() - 0.5) * sr.w : C.x + (Math.random() - 0.5) * 50 * sc
    const py = sr ? sr.cy + (Math.random() - 0.5) * sr.h : C.y + (Math.random() - 0.5) * 20 * sc
    w.parts.push({
      x: px,
      y: py,
      px,
      py,
      vx: sr ? (Math.random() - 0.5) * 120 : 0,
      vy: sr ? -Math.random() * 120 : 0,
      a: Math.random() * Math.PI * 2,
      r: Math.random(),
      sp: (0.7 + Math.random() * 0.9) * (Math.random() < 0.5 ? 1 : -1),
    })
  }
  w.spawn = null

  const T = s.t
  const still = s.reduced || (s.selected !== null && !focused)
  w.burst = s.reduced ? 0 : Math.max(0, w.burst - dt * 1.3)
  const bu = w.burst * w.burst * (3 - 2 * w.burst)
  let pulse = 0
  if (w.needs && !s.reduced) {
    const ph = ((T + w.num * 0.37) % 2.2) / 2.2
    pulse = ph < 0.35 ? Math.sin((ph / 0.35) * Math.PI) : 0
    ctx.strokeStyle = tint(cfg.sig, 0.4 * (1 - ph) * (still ? 0.5 : 1))
    ctx.lineWidth = 1.2
    ctx.beginPath()
    ctx.ellipse(F0.x, F0.y, 40 * sc * (1 + ph * 1.4), 11 * sc * (1 + ph * 1.4), 0, 0, Math.PI * 2)
    ctx.stroke()
  }
  const br = still ? 0 : Math.sin(T * (idle ? 0.35 : working ? 1.4 : 0.7) + w.num) * (idle ? 0.02 : working ? 0.08 : 0.04)
  ctx.lineCap = 'round'
  for (let i = 0; i < w.parts.length; i++) {
    const p = w.parts[i]
    let tx: number
    let ty: number
    if (w.status !== 'leaving') {
      if (!still) p.a += p.sp * dt * ((idle ? 0.02 : working ? 0.14 : 0.05) + bu * 1.6)
      const R = w.needs ? (4 + p.r * 9) * sc * (1 + pulse * 0.6) : (6 + p.r * 14) * sc
      const scl = 1 + br + bu * 0.9
      tx = C.x + Math.cos(p.a) * R * 1.5 * scl
      ty = C.y + Math.sin(p.a) * R * 0.6 * scl
    } else {
      tx = C.x + (40 + w.leaveT * (420 + p.r * 520)) * sc
      ty = C.y - (10 + p.r * 30) * sc * w.leaveT * 2 + Math.sin(i) * 5
    }
    p.px = p.x
    p.py = p.y
    if (s.reduced) {
      p.x = tx
      p.y = ty
    } else {
      p.vx += (tx - p.x) * 80 * dt
      p.vy += (ty - p.y) * 80 * dt
      const damp = Math.pow(0.003, dt)
      p.vx *= damp
      p.vy *= damp
      p.x += p.vx * dt
      p.y += p.vy * dt
    }
    ctx.strokeStyle = tint(col, depthA * fade * (0.55 + p.r * 0.45) * (idle ? 0.45 : 1))
    ctx.lineWidth = 1.1 + sc * 1.1
    ctx.beginPath()
    ctx.moveTo(p.px, p.py)
    ctx.lineTo(p.x + 0.01, p.y + 0.01)
    ctx.stroke()
  }

  if (w.status === 'leaving') return
  const fs = Math.max(10, Math.min(13, 9 + sc * 3))
  const ly = F0.y + 22 * sc + 12
  ctx.textAlign = 'center'
  ctx.textBaseline = 'alphabetic'
  let title = w.title
  ctx.font = `500 ${fs}px "Instrument Sans", system-ui, sans-serif`
  const maxW = 180 * Math.max(0.7, sc)
  while (title.length > 6 && ctx.measureText(title).width > maxW) title = title.slice(0, -2)
  if (title !== w.title) title = `${title.replace(/\s+$/, '')}…`
  const showTitle = w.needs || s.hover === w.num || focused || s.swarms.length <= LABEL_TITLES_UP_TO
  if (!showTitle) {
    ctx.font = `${fs - 1}px "JetBrains Mono", ui-monospace, monospace`
    ctx.fillStyle = tint(cfg.ink, depthA * 0.7)
    ctx.fillText(`#${w.num}`, C.x, ly)
    return
  }
  ctx.fillStyle = tint(cfg.ink, Math.min(1, depthA + 0.15))
  ctx.fillText(title, C.x, ly)
  ctx.font = `${fs - 1}px "JetBrains Mono", ui-monospace, monospace`
  ctx.fillStyle = tint(cfg.ink, Math.min(1, depthA * 0.75))
  const sub = `#${w.num}${w.note ? ` · ${w.note}` : ''}`
  ctx.fillText(sub, C.x, ly + fs + 3)
}

function drawCard(ctx: CanvasRenderingContext2D, cfg: Colours, x: number, y: number, sc: number, it: Card, alpha: number) {
  const w = 124 * sc
  const h = 38 * sc
  ctx.save()
  ctx.globalAlpha = alpha
  ctx.fillStyle = cfg.raised
  ctx.strokeStyle = tint(cfg.ink, 0.45)
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.roundRect(x - w / 2, y - h / 2, w, h, 6 * sc)
  ctx.fill()
  ctx.stroke()
  ctx.textAlign = 'left'
  ctx.textBaseline = 'alphabetic'
  ctx.fillStyle = tint(cfg.sub, 1)
  ctx.font = `${Math.max(8, 9 * sc)}px "JetBrains Mono", ui-monospace, monospace`
  ctx.fillText(`#${it.num}`, x - w / 2 + 8 * sc, y - 3 * sc)
  ctx.fillStyle = tint(cfg.ink, 1)
  ctx.font = `500 ${Math.max(9, 11 * sc)}px "Instrument Sans", system-ui, sans-serif`
  let t = it.title
  while (t.length > 4 && ctx.measureText(t).width > w - 16 * sc) t = t.slice(0, -2)
  if (t !== it.title) t = `${t.replace(/\s+$/, '')}…`
  ctx.fillText(t, x - w / 2 + 8 * sc, y + 11 * sc)
  ctx.restore()
}

function drawDeck(ctx: CanvasRenderingContext2D, s: S, P: Proj, cfg: Colours, dt: number) {
  const lp = P(DECK_X, 0)
  ctx.textAlign = 'center'
  ctx.textBaseline = 'alphabetic'
  ctx.fillStyle = tint(cfg.ink, 0.55)
  ctx.font = '500 13px "Instrument Sans", system-ui, sans-serif'
  ctx.fillText('Queue', lp.x, lp.y + 22)
  ctx.fillStyle = tint(cfg.ink, 0.4)
  ctx.font = '10px "JetBrains Mono", ui-monospace, monospace'
  ctx.fillText(s.queue.length ? String(s.queue.length) : 'empty', lp.x, lp.y + 37)
  if (s.queue[0]) {
    const C = P(DECK_X, 1.6, 0.05)
    drawCard(ctx, cfg, C.x, C.y, C.s, s.queue[0], 1)
  }
  const e = s.entering
  if (!e) return
  e.t += dt / 0.96
  const from = P(DECK_X, 1.6, 0.05)
  const to = P(LANDING.x, LANDING.z, 0.32)
  const u = Math.min(1, e.t)
  const k = u < 0.5 ? 2 * u * u : 1 - Math.pow(-2 * u + 2, 2) / 2
  const x = from.x + (to.x - from.x) * k
  const y = from.y + (to.y - from.y) * k - Math.sin(u * Math.PI) * 34
  drawCard(ctx, cfg, x, y, from.s * (1 - 0.55 * k), e.issue, u < 0.8 ? 1 : (1 - u) / 0.2)
  if (e.t >= 1) {
    s.swarms.push(swarm(e.issue, e.lane, e.needs, e.working, e.note, { cx: to.x, cy: to.y, w: 64 * to.s, h: 14 }))
    s.entering = null
  }
}
