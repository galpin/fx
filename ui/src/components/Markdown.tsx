import DOMPurify from 'dompurify'
import { marked } from 'marked'
import { useMemo } from 'react'

// Issue bodies and comments come from anyone, hence DOMPurify.
export function Markdown({ text, className = '' }: { text: string; className?: string }) {
  const html = useMemo(() => DOMPurify.sanitize(marked.parse(text, { async: false, gfm: true })), [text])
  return <div className={`md ${className}`} dangerouslySetInnerHTML={{ __html: html }} />
}
