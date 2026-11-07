import type { Decision } from '@/lib/issues'

export function ReviewNeeded({ decision, compact = false }: { decision: Decision | null; compact?: boolean }) {
  if (!decision) return null
  return (
    <dl aria-label="Review needed" className={`m-0 grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 text-xs text-muted-foreground ${compact ? '' : 'text-[13px]'}`}>
      <dt>spec</dt>
      <dd className="m-0">
        <span className="text-foreground">{decision.spec}</span> · {decision.spec_reason}
      </dd>
      <dt>human</dt>
      <dd className="m-0">
        <span className="text-foreground">{decision.human}</span> · {decision.human_reason}
      </dd>
      {decision.floors.length > 0 && (
        <>
          <dt>floors</dt>
          <dd className="m-0 break-words">{decision.floors.join(', ')}</dd>
        </>
      )}
    </dl>
  )
}
