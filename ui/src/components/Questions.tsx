import { useState } from 'react'
import { Button } from '@/components/ui/button'
import type { Question } from '@/lib/issues'

type Props = {
  questions: Question[]
  onAnswer: (answers: string[]) => Promise<boolean>
}

export function Questions({ questions, onAnswer }: Props) {
  const [answers, setAnswers] = useState(() => questions.map((q) => q.recommended ?? ''))
  const [busy, setBusy] = useState(false)
  const ready = !busy && answers.every((a) => a.trim() !== '')
  const set = (at: number, answer: string) => setAnswers(answers.map((a, i) => (i === at ? answer : a)))
  const submit = () => {
    setBusy(true)
    onAnswer(answers.map((a) => a.trim())).finally(() => setBusy(false))
  }
  return (
    <section aria-label="Questions" className="flex flex-col gap-4 rounded-md border border-input bg-card px-4 py-3">
      {questions.map((q, at) => (
        <fieldset key={q.question} className="m-0 flex min-w-0 flex-col gap-2 border-0 p-0">
          <legend className="mb-2 p-0 text-sm font-semibold">{q.question}</legend>
          {q.options.length === 0 ? (
            <textarea
              aria-label={q.question}
              rows={2}
              value={answers[at]}
              onChange={(e) => set(at, e.target.value)}
              className="box-border min-h-[56px] w-full resize-y rounded-md border border-input bg-popover px-3 py-2 text-sm leading-[1.5] outline-none focus-visible:border-ring"
            />
          ) : (
            q.options.map((o) => (
              <label key={o} className="flex cursor-pointer items-center gap-2 text-sm">
                <input type="radio" name={`q${at}`} checked={answers[at] === o} onChange={() => set(at, o)} className="size-4 accent-foreground" />
                <span>{o}</span>
                {o === q.recommended && <span className="text-xs text-muted-foreground">Recommended</span>}
              </label>
            ))
          )}
        </fieldset>
      ))}
      <div className="flex justify-end">
        <Button disabled={!ready} onClick={submit} className="text-[13px]">
          Submit answers
        </Button>
      </div>
    </section>
  )
}
