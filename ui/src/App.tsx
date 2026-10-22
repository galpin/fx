import { useEffect, useMemo, useState } from 'react'
import { Header } from '@/components/Header'
import { api } from '@/lib/api'
import { useKeys } from '@/lib/keys'
import { useTheme } from '@/lib/theme'

export type View = 'issues' | 'agents'

export function App() {
  const [repo, setRepo] = useState('')
  const [view, setView] = useState<View>('issues')
  const [dark, toggleTheme] = useTheme()

  useEffect(() => {
    api<{ repo: string }>('project').then((p) => setRepo(p.repo))
  }, [])

  useKeys(
    useMemo(
      () => ({
        '1': () => setView('issues'),
        '2': () => setView('agents'),
        Escape: () => {},
      }),
      [],
    ),
  )

  return (
    <div className="flex min-h-screen flex-col">
      <Header repo={repo} view={view} onView={setView} dark={dark} onTheme={toggleTheme} />
      <div className="stage relative flex min-h-[720px] flex-1 overflow-hidden">
        <section aria-label="Agents" className={`layer layer-agents bg-floor ${view === 'agents' ? '' : 'is-away'}`} />
        <section aria-label="Issues" className={`layer layer-issues overflow-auto bg-background ${view === 'issues' ? '' : 'is-away'}`} />
      </div>
    </div>
  )
}
