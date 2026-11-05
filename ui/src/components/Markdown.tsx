import DOMPurify from 'dompurify'
import { marked } from 'marked'
import { type Ref, useMemo } from 'react'

// Issue bodies and comments come from anyone, hence DOMPurify.
export function Markdown({ text, className = '', ref }: { text: string; className?: string; ref?: Ref<HTMLDivElement> }) {
  const html = useMemo(() => DOMPurify.sanitize(marked.parse(text, { async: false, gfm: true })), [text])
  return <div ref={ref} className={`md ${className}`} dangerouslySetInnerHTML={{ __html: html }} />
}
