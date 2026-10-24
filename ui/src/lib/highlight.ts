import hljs from 'highlight.js/lib/core'
import bash from 'highlight.js/lib/languages/bash'
import csharp from 'highlight.js/lib/languages/csharp'
import css from 'highlight.js/lib/languages/css'
import diff from 'highlight.js/lib/languages/diff'
import go from 'highlight.js/lib/languages/go'
import ini from 'highlight.js/lib/languages/ini'
import javascript from 'highlight.js/lib/languages/javascript'
import json from 'highlight.js/lib/languages/json'
import markdown from 'highlight.js/lib/languages/markdown'
import python from 'highlight.js/lib/languages/python'
import rust from 'highlight.js/lib/languages/rust'
import sql from 'highlight.js/lib/languages/sql'
import typescript from 'highlight.js/lib/languages/typescript'
import xml from 'highlight.js/lib/languages/xml'
import yaml from 'highlight.js/lib/languages/yaml'

const languages = { bash, csharp, css, diff, go, ini, javascript, json, markdown, python, rust, sql, typescript, xml, yaml }
for (const [name, language] of Object.entries(languages)) hljs.registerLanguage(name, language)

const byExtension: Record<string, keyof typeof languages> = {
  rs: 'rust',
  ts: 'typescript',
  tsx: 'typescript',
  js: 'javascript',
  jsx: 'javascript',
  mjs: 'javascript',
  cjs: 'javascript',
  json: 'json',
  css: 'css',
  html: 'xml',
  xml: 'xml',
  svg: 'xml',
  md: 'markdown',
  yml: 'yaml',
  yaml: 'yaml',
  toml: 'ini',
  ini: 'ini',
  sh: 'bash',
  bash: 'bash',
  py: 'python',
  go: 'go',
  cs: 'csharp',
  csx: 'csharp',
  sql: 'sql',
  diff: 'diff',
  patch: 'diff',
}

export type Line = { type: 'add' | 'del' | 'normal'; content: string }

const limit = 500
const cache = new Map<string, string[]>()

function splitLines(html: string): string[] {
  const lines: string[] = []
  const open: string[] = []
  let line = ''
  for (const part of html.split(/(<span class="[^"]*">|<\/span>|\n)/)) {
    if (part === '\n') {
      lines.push(line + '</span>'.repeat(open.length))
      line = open.join('')
    } else {
      if (part === '</span>') open.pop()
      else if (part.startsWith('<span')) open.push(part)
      line += part
    }
  }
  lines.push(line + '</span>'.repeat(open.length))
  return lines
}

function highlightSide(language: string, text: string): string[] {
  const key = `${language}\0${text}`
  const hit = cache.get(key)
  if (hit) return hit
  const lines = splitLines(hljs.highlight(text, { language, ignoreIllegals: true }).value)
  if (cache.size >= limit) cache.clear()
  cache.set(key, lines)
  return lines
}

export function languageOf(path: string): string | null {
  return byExtension[path.slice(path.lastIndexOf('.') + 1).toLowerCase()] ?? null
}

export function highlightHunk(path: string, lines: Line[]): string[] | null {
  const language = languageOf(path)
  if (!language) return null
  const side = (type: Line['type']) => lines.filter((l) => l.type === 'normal' || l.type === type).map((l) => l.content.slice(1))
  const old = highlightSide(language, side('del').join('\n'))
  const next = highlightSide(language, side('add').join('\n'))
  let o = 0
  let n = 0
  return lines.map((l) => {
    if (l.type === 'del') return old[o++]
    if (l.type === 'add') return next[n++]
    o++
    return next[n++]
  })
}
