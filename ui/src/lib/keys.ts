import { useEffect, useRef } from 'react'

type Press = {
  key: string
  ctrlKey: boolean
  metaKey: boolean
  altKey: boolean
  target: { closest: (selector: string) => unknown } | null
}

export function binding(bindings: Record<string, () => void>, e: Press) {
  if (e.metaKey || e.altKey) return undefined
  if (e.ctrlKey) return bindings[`Ctrl+${e.key}`]
  if (e.target?.closest('input, textarea, select, [contenteditable]')) return undefined
  return bindings[e.key]
}

export function useKeys(bindings: Record<string, () => void>) {
  const current = useRef(bindings)
  current.current = bindings
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const action = binding(current.current, { ...e, target: e.target as HTMLElement | null })
      if (!action) return
      e.preventDefault()
      action()
    }
    window.addEventListener('keydown', onKey, true)
    return () => window.removeEventListener('keydown', onKey, true)
  }, [])
}
