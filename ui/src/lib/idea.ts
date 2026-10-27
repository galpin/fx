const TITLE_MAX = 72

export function splitIdea(idea: string): { title: string; body: string } | null {
  const text = idea.trim()
  if (!text) return null
  const newline = text.indexOf('\n')
  const first = (newline < 0 ? text : text.slice(0, newline)).trim()
  const rest = newline < 0 ? '' : text.slice(newline + 1)
  const end = cut(first)
  return { title: first.slice(0, end).trimEnd(), body: `${first.slice(end).trimStart()}\n${rest}`.trim() }
}

function cut(line: string) {
  if ([...line].length <= TITLE_MAX) return line.length
  const end = [...line].slice(0, TITLE_MAX).join('').length
  if (line[end] === ' ') return end
  const space = line.lastIndexOf(' ', end - 1)
  return space < 0 ? end : space
}
