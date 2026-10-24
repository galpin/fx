import { useLayoutEffect } from 'react'
import type { GlobalProvider } from '@ladle/react'
import './ladle.css'

export const Provider: GlobalProvider = ({ children, globalState }) => {
  const dark = globalState.theme === 'dark' || (globalState.theme === 'auto' && matchMedia('(prefers-color-scheme: dark)').matches)
  useLayoutEffect(() => {
    document.documentElement.classList.toggle('dark', dark)
  }, [dark])
  return <div className="text-foreground">{children}</div>
}
