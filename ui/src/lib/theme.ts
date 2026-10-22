import { useEffect, useState } from 'react'

const KEY = 'fx.theme'
const system = matchMedia('(prefers-color-scheme: dark)')

function stored(): boolean | null {
  try {
    const saved = localStorage.getItem(KEY)
    return saved === null ? null : saved === 'mocha'
  } catch {
    return null
  }
}

// Whether the page is dark (Mocha), following the system until the person chooses.
export function useTheme(): [boolean, () => void] {
  const [choice, setChoice] = useState(stored)
  const [systemDark, setSystemDark] = useState(system.matches)
  useEffect(() => {
    const follow = (e: MediaQueryListEvent) => setSystemDark(e.matches)
    system.addEventListener('change', follow)
    return () => system.removeEventListener('change', follow)
  }, [])
  const dark = choice ?? systemDark
  useEffect(() => {
    document.documentElement.classList.toggle('dark', dark)
    document.documentElement.style.colorScheme = dark ? 'dark' : 'light'
  }, [dark])
  const toggle = () => {
    setChoice(!dark)
    try {
      localStorage.setItem(KEY, dark ? 'latte' : 'mocha')
    } catch {
      // Private mode: the choice lasts for the page only.
    }
  }
  return [dark, toggle]
}
