import '@xterm/xterm/css/xterm.css'
import { FitAddon } from '@xterm/addon-fit'
import { Terminal as Xterm, type ITheme } from '@xterm/xterm'
import { useEffect, useRef, useState } from 'react'
import { Button } from '@/components/ui/button'
import { api, token } from '@/lib/api'

function theme(): ITheme {
  const style = getComputedStyle(document.documentElement)
  const read = (name: string) => style.getPropertyValue(name).trim()
  const foreground = read('--code-foreground')
  return {
    background: read('--code'),
    foreground,
    cursor: foreground,
    brightBlack: read('--muted-foreground'),
    scrollbarSliderBackground: read('--border'),
    scrollbarSliderHoverBackground: read('--muted-foreground'),
    scrollbarSliderActiveBackground: read('--muted-foreground'),
  }
}

// One write at a time, or parallel requests arrive out of order.
function sender(route: string) {
  let typed = ''
  let sending = false
  const flush = () => {
    if (sending || !typed) return
    const data = typed
    typed = ''
    sending = true
    api(`${route}/input`, 'POST', { data })
      .catch(() => {})
      .finally(() => {
        sending = false
        flush()
      })
  }
  return (data: string) => {
    typed += data
    flush()
  }
}

function connect(route: string, term: Xterm, onOutput: () => void, onPath: (path: string) => void, onExit: (code: number) => void, onFail: (why: string) => void) {
  let source: EventSource | undefined
  let closed = false
  api<{ path: string }>(route, 'POST')
    .then((r) => {
      if (closed) return
      onPath(r.path)
      source = new EventSource(`/api/${route}?t=${token()}`)
      source.addEventListener('data', (e) => {
        term.write(JSON.parse(e.data) as string)
        onOutput()
      })
      source.addEventListener('exited', (e) => {
        onExit((JSON.parse(e.data) as { code: number }).code)
        source?.close()
      })
      term.focus()
    })
    .catch((e: Error) => {
      if (!closed) onFail(e.message)
    })
  return () => {
    closed = true
    source?.close()
  }
}

type Props = { route: string; onOutput?: () => void; active?: boolean }

export function Terminal({ route, onOutput, active = true }: Props) {
  const output = useRef(onOutput)
  output.current = onOutput
  const current = useRef<Xterm>(null)
  const host = useRef<HTMLDivElement>(null)
  const [path, setPath] = useState('')
  const [exit, setExit] = useState<number | null>(null)
  const [shell, setShell] = useState(0)
  const [failed, setFailed] = useState<string | null>(null)

  useEffect(() => {
    const element = host.current
    if (!element) return
    const term = new Xterm({ theme: theme(), fontFamily: 'JetBrains Mono, ui-monospace, monospace', fontSize: 12, cursorBlink: true })
    const fit = new FitAddon()
    term.loadAddon(fit)
    term.open(element)
    term.attachCustomKeyEventHandler((e) => !(e.ctrlKey && e.key === '`'))
    current.current = term
    const sizes = new ResizeObserver(() => {
      if (element.clientWidth === 0) return
      fit.fit()
      api(`${route}/resize`, 'POST', { cols: term.cols, rows: term.rows }).catch(() => {})
    })
    const themes = new MutationObserver(() => (term.options.theme = theme()))
    themes.observe(document.documentElement, { attributes: true, attributeFilter: ['class'] })
    const input = term.onData(sender(route))
    const close = connect(
      route,
      term,
      () => output.current?.(),
      (p) => {
        setPath(p)
        sizes.observe(element)
      },
      setExit,
      setFailed,
    )
    return () => {
      close()
      sizes.disconnect()
      themes.disconnect()
      input.dispose()
      current.current = null
      term.dispose()
    }
  }, [route, shell])

  useEffect(() => {
    if (active) current.current?.focus()
  }, [active])

  const again = () => {
    setExit(null)
    setFailed(null)
    setShell((n) => n + 1)
  }
  return (
    <div className="flex min-h-0 flex-1 flex-col bg-code text-code-foreground">
      <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-2 border-b border-border px-4 py-1.5 font-mono text-xs text-muted-foreground">
        <span>{path}</span>
        {(exit !== null || failed) && (
          <span className="flex items-center gap-2">
            {failed ?? `The shell ended (exit ${exit}).`}
            <Button variant="outline" size="sm" onClick={again} className="h-7 border-input bg-transparent text-xs">
              New shell
            </Button>
          </span>
        )}
      </div>
      <div className="relative min-h-0 flex-1 px-2 pt-2">
        <div className="relative size-full">
          <div ref={host} className="absolute inset-0 overflow-hidden" />
        </div>
      </div>
    </div>
  )
}
