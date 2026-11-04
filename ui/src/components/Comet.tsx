import { useEffect, useRef } from 'react'
export type Kind = 'working' | 'needs'

const SIZE = 20
const RING = 6.5
const LANE = 0.75
const GATHERED = 1.2
const TAIL = 7
const TAIL_STEP = 0.012
const IN = 0.45
const HOLD = 0.62
const TURN = 0.08

export const beat = (needs: number) => (needs > 0 ? 2400 : 4800)

const ease = (x: number) => x * x * (3 - 2 * x)

export function at(phase: number, kind: Kind) {
  const ring = kind === 'needs' ? RING * LANE : RING
  const swirl = kind === 'needs' ? 1.5 : 1
  const out = phase < IN ? 1 - ease(phase / IN) : phase < HOLD ? 0 : ease((phase - HOLD) / (1 - HOLD))
  const sign = phase < IN ? -1 : 1
  return { radius: GATHERED + (ring - GATHERED) * out, angle: sign * Math.PI * swirl * out }
}

export function particles(working: number, needs: number): Kind[] {
  const kinds: Kind[] = [...Array<Kind>(needs).fill('needs'), ...Array<Kind>(working).fill('working')]
  if (!kinds.length) return []
  return Array.from({ length: Math.max(3, kinds.length) }, (_, i) => kinds[i % kinds.length])
}

function paint(ctx: CanvasRenderingContext2D, kinds: Kind[], time: number, needs: number, reduced: boolean) {
  const s = getComputedStyle(document.documentElement)
  const colour = { working: s.getPropertyValue('--working').trim(), needs: s.getPropertyValue('--signal').trim() }
  ctx.clearRect(0, 0, SIZE, SIZE)
  const period = beat(needs)
  kinds.forEach((kind, i) => {
    const base = (2 * Math.PI * i) / kinds.length
    ctx.fillStyle = colour[kind]
    for (let k = reduced ? 0 : TAIL - 1; k >= 0; k--) {
      const t = time / period - k * TAIL_STEP
      const phase = reduced ? IN : t - Math.floor(t)
      const p = at(phase, kind)
      const angle = base + p.angle + (reduced ? 0 : t * TURN * 2 * Math.PI)
      const alpha = 1 - k / TAIL
      ctx.globalAlpha = alpha
      ctx.beginPath()
      ctx.arc(SIZE / 2 + Math.cos(angle) * p.radius, SIZE / 2 + Math.sin(angle) * p.radius, k === 0 ? 1.3 : 1.3 * alpha, 0, 2 * Math.PI)
      ctx.fill()
    }
  })
}

export function Comet({ working, needs }: { working: number; needs: number }) {
  const ref = useRef<HTMLCanvasElement>(null)
  const kinds = particles(working, needs)
  const count = kinds.length
  useEffect(() => {
    const canvas = ref.current
    if (!canvas || !count) return
    const ctx = canvas.getContext('2d')!
    const ratio = window.devicePixelRatio || 1
    canvas.width = SIZE * ratio
    canvas.height = SIZE * ratio
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0)
    const motion = matchMedia('(prefers-reduced-motion: reduce)')
    let frame = 0
    let now = 0
    const draw = () => paint(ctx, kinds, now, needs, motion.matches)
    const tick = (t: number) => {
      now = t
      draw()
      frame = requestAnimationFrame(tick)
    }
    const start = () => {
      cancelAnimationFrame(frame)
      if (motion.matches) draw()
      else if (!document.hidden) frame = requestAnimationFrame(tick)
    }
    const theme = new MutationObserver(draw)
    theme.observe(document.documentElement, { attributes: true, attributeFilter: ['class'] })
    document.addEventListener('visibilitychange', start)
    motion.addEventListener('change', start)
    start()
    return () => {
      cancelAnimationFrame(frame)
      theme.disconnect()
      document.removeEventListener('visibilitychange', start)
      motion.removeEventListener('change', start)
    }
  }, [count, working, needs])
  if (!count) return null
  return <canvas ref={ref} aria-hidden="true" style={{ width: SIZE, height: SIZE }} />
}
