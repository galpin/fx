// Ported from docs/design/prototype/floor.prototype.html (catShape, drawCat, petCat).
export type Rgb = [number, number, number]
export type P = { x: number; y: number; s: number }
export type Proj = (x: number, z: number, y?: number) => P
type Part = { x: number; y: number; vx: number; vy: number; ox: number; oy: number; tag: string; r: number }
export type Cat = {
  state: 'forming' | 'sleeping' | 'leaving'
  t: number
  parts: Part[]
  zT: number
  zs: { t: number; x: number; y: number }[]
  twitch: number
  purr: number
  hearts: { t: number; dx: number }[]
}
export type CatColours = { rainbow: Rgb[]; pink: Rgb; sub: Rgb }
export type CatState = {
  cat: Cat | null
  catPreview: boolean
  idleT: number
  mouse: { x: number; y: number } | null
  catAt: { x: number; y: number; sc: number } | null
  t: number
  reduced: boolean
}

export const tint = (c: Rgb, a: number) => `rgba(${c[0]},${c[1]},${c[2]},${a})` // design-ok: the channels come from the tokens

const SHAPE: [number, number, string][] = (() => {
  const pts: [number, number, string][] = []
  const ring = (cx: number, cy: number, rx: number, ry: number, n: number, tag: string, a0 = 0, a1 = Math.PI * 2) => {
    for (let k = 0; k < n; k++) {
      const u = a0 + (a1 - a0) * (k / (a1 - a0 === Math.PI * 2 ? n : n - 1))
      pts.push([cx + Math.cos(u) * rx, cy + Math.sin(u) * ry, tag])
    }
  }
  ring(10, 6, 38, 20, 32, 'b')
  for (let i = 0; i <= 16; i++) {
    const t = i / 16
    const x = 44 - t * 62
    const y = 16 + Math.sin(t * Math.PI) * 11
    pts.push([x, y, i > 12 ? 'tt' : 't'], [x + 1.5, y + 3, i > 12 ? 'tt' : 't'])
  }
  ring(-32, -6, 21, 19, 30, 'h')
  const ear = (bx: number, tipx: number, tipy: number, ex: number, tag: string) => {
    for (let k = 0; k <= 5; k++) {
      const u = k / 5
      pts.push([bx + (tipx - bx) * u, -18 + (tipy + 18) * u, tag], [tipx + (ex - tipx) * u, tipy + (-20 - tipy) * u, tag])
    }
  }
  ear(-49, -46, -37, -36, 'el')
  ear(-28, -18, -37, -15, 'er')
  ring(-40, -6, 4, 2.6, 6, 'e', 0.15, Math.PI - 0.15)
  ring(-24, -6, 4, 2.6, 6, 'e', 0.15, Math.PI - 0.15)
  pts.push([-32, 0, 'n'], [-31, 0.6, 'n'], [-33, 0.6, 'n'])
  ring(-46, 3, 3.5, 2, 5, 'k')
  ring(-18, 3, 3.5, 2, 5, 'k')
  ring(-38, 13, 5, 3, 8, 'p')
  ring(-25, 14, 5, 3, 8, 'p')
  return pts
})()

const HEADISH = new Set(['h', 'el', 'er', 'e', 'n', 'k'])

export function petCat(s: CatState) {
  const cat = s.cat
  if (!cat || cat.state === 'leaving') return
  if (cat.hearts.length < 3) cat.hearts.push({ t: 0, dx: (Math.random() - 0.5) * 16 })
  cat.purr = 0.96
  cat.twitch = 0.36
}

export function underCat(s: CatState, x: number, y: number): boolean {
  const at = s.catAt
  return !!at && Math.abs(x - at.x) < 66 * at.sc && Math.abs(y - at.y + 4 * at.sc) < 38 * at.sc
}

export function drawCat(ctx: CanvasRenderingContext2D, s: CatState, P: Proj, cfg: CatColours, idle: boolean, W: number, H: number, dt: number) {
  s.idleT = idle ? s.idleT + dt : 0
  const want = s.catPreview || s.idleT > 1.5
  let cat = s.cat
  if (want && (!cat || cat.state === 'leaving')) {
    const parts = SHAPE.map((p) => ({ x: Math.random() * W, y: H * (0.35 + Math.random() * 0.5), vx: 0, vy: 0, ox: p[0], oy: p[1], tag: p[2], r: Math.random() }))
    cat = s.cat = { state: 'forming', t: 0, parts, zT: 0, zs: [], twitch: 0, purr: 0, hearts: [] }
  } else if (!want && cat && cat.state !== 'leaving') {
    cat.state = 'leaving'
    cat.t = 0
  }
  if (!cat) return
  cat.t += dt
  const C = P(0, 3, 0.02)
  const sc = C.s * 1.15
  s.catAt = cat.state !== 'leaving' ? { x: C.x, y: C.y, sc } : null
  cat.purr = Math.max(0, cat.purr - dt)
  const purr = s.reduced ? 0 : Math.min(1, cat.purr / 0.3)
  const breathe = s.reduced ? 1 : 1 + Math.sin(s.t * 1.1) * 0.025
  const m = s.mouse
  if (m && cat.state !== 'leaving' && Math.abs(m.x - C.x) < 70 * sc && Math.abs(m.y - C.y) < 40 * sc && cat.twitch <= 0) cat.twitch = 0.36
  cat.twitch = Math.max(0, cat.twitch - dt)
  const tw = cat.twitch > 0 ? Math.sin(((0.36 - cat.twitch) / 0.36) * Math.PI) : 0
  const exit = P(-3.7, 1.6, 0.32)
  let done = true
  ctx.lineCap = 'round'
  cat.parts.forEach((p, j) => {
    let tx: number
    let ty: number
    let alpha: number
    if (cat.state === 'leaving') {
      tx = exit.x + (p.r - 0.5) * 30
      ty = exit.y + (p.r - 0.5) * 12
      alpha = Math.max(0, 1 - cat.t / 0.96)
    } else {
      let ox = p.ox
      let oy = p.oy
      if (purr > 0) {
        ox += Math.sin(s.t * 61 + j * 1.7) * 0.9 * purr
        oy += Math.cos(s.t * 53 + j * 2.3) * 0.9 * purr
      }
      const headish = HEADISH.has(p.tag)
      if (p.tag === 'er') {
        ox += tw * 3
        oy -= tw * 3
      }
      if (p.tag === 'b' || p.tag === 't' || p.tag === 'tt') {
        ox *= breathe
        oy *= breathe
      }
      if (p.tag === 'tt' && !s.reduced) oy += Math.sin(s.t * 2.2) * 2.5
      if (headish && !s.reduced) oy += Math.sin(s.t * 1.1 + 0.6) * 0.8
      tx = C.x + ox * sc
      ty = C.y + oy * sc
      alpha = Math.min(1, cat.t / 1.2) * 0.8
    }
    const px = p.x
    const py = p.y
    if (s.reduced) {
      p.x = tx
      p.y = ty
    } else {
      const k = cat.state === 'leaving' ? 18 : 10
      p.vx += (tx - p.x) * k * dt
      p.vy += (ty - p.y) * k * dt
      const d = Math.pow(0.02, dt)
      p.vx *= d
      p.vy *= d
      p.x += p.vx * dt
      p.y += p.vy * dt
    }
    if (Math.abs(tx - p.x) + Math.abs(ty - p.y) > 2) done = false
    const RB = cfg.rainbow
    const nR = RB.length
    const hf = ((((p.ox + 60) / 120) * nR + (s.reduced ? 0 : s.t * 0.25)) % nR + nR) % nR
    const h0 = Math.floor(hf)
    const h1 = (h0 + 1) % nR
    const hu = hf - h0
    let rc: Rgb = [
      Math.round(RB[h0][0] + (RB[h1][0] - RB[h0][0]) * hu),
      Math.round(RB[h0][1] + (RB[h1][1] - RB[h0][1]) * hu),
      Math.round(RB[h0][2] + (RB[h1][2] - RB[h0][2]) * hu),
    ]
    if (p.tag === 'n' || p.tag === 'k') rc = cfg.pink
    ctx.strokeStyle = tint(rc, alpha * (p.tag === 'k' ? 0.7 : 1))
    ctx.lineWidth = p.tag === 'e' ? 1.4 : 1.9
    ctx.beginPath()
    ctx.moveTo(px, py)
    ctx.lineTo(p.x + 0.01, p.y + 0.01)
    ctx.stroke()
  })
  if (cat.state === 'forming' && done && cat.t > 1) cat.state = 'sleeping'
  if (cat.state === 'leaving' && cat.t > 0.96) {
    s.cat = null
    return
  }
  for (let i = cat.hearts.length - 1; i >= 0; i--) {
    const hh = cat.hearts[i]
    hh.t += dt
    const hu = hh.t / 1.44
    if (hu >= 1) {
      cat.hearts.splice(i, 1)
      continue
    }
    const hx = C.x + (-32 + hh.dx) * sc + (s.reduced ? 0 : Math.sin(hu * 6 + hh.dx) * 4)
    const hy = C.y - 30 * sc - (s.reduced ? 0 : hu * 46 * sc)
    const hs = 5 * sc * (0.8 + 0.4 * Math.min(1, hu * 4))
    ctx.fillStyle = tint(cfg.pink, 0.9 * Math.sin(hu * Math.PI))
    ctx.beginPath()
    ctx.moveTo(hx, hy + hs * 0.9)
    ctx.bezierCurveTo(hx - hs * 1.6, hy - hs * 0.1, hx - hs * 0.7, hy - hs * 1.3, hx, hy - hs * 0.45)
    ctx.bezierCurveTo(hx + hs * 0.7, hy - hs * 1.3, hx + hs * 1.6, hy - hs * 0.1, hx, hy + hs * 0.9)
    ctx.fill()
  }
  if (cat.state === 'sleeping' && !s.reduced) {
    cat.zT -= dt
    if (cat.zT <= 0) {
      cat.zs.push({ t: 0, x: C.x - 36 * sc, y: C.y - 30 * sc })
      cat.zT = 2.4
    }
    ctx.textAlign = 'center'
    for (let z = cat.zs.length - 1; z >= 0; z--) {
      const Z = cat.zs[z]
      Z.t += dt
      if (Z.t > 2.4) {
        cat.zs.splice(z, 1)
        continue
      }
      const u = Z.t / 2.4
      ctx.fillStyle = tint(cfg.sub, 0.7 * Math.sin(u * Math.PI))
      ctx.font = `${10 + u * 6}px "Instrument Sans", system-ui, sans-serif`
      ctx.fillText('z', Z.x - u * 14 * sc, Z.y - u * 40 * sc)
    }
  }
}
