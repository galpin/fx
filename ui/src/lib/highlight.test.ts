import hljs from 'highlight.js/lib/core'
import { expect, test, vi } from 'vitest'
import { highlightHunk, type Line } from './highlight'

const lines = (...rows: string[]): Line[] =>
  rows.map((r) => ({ type: r[0] === '+' ? 'add' : r[0] === '-' ? 'del' : 'normal', content: r[0] === '+' || r[0] === '-' ? r : ` ${r.slice(1)}` }))

test('a recognised file gets one coloured line per input line', () => {
  const out = highlightHunk('src/cost.rs', lines(' fn main() {', '-    let a = 1;', '+    let a = "x";', ' }'))
  expect(out).toHaveLength(4)
  expect(out![0]).toContain('<span class="hljs-keyword">fn</span>')
  expect(out![2]).toContain('hljs-string')
  expect(out![1]).not.toContain('hljs-string')
})

test('a C# file is coloured', () => {
  const out = highlightHunk('Program.cs', lines('+public class Foo { }'))!
  expect(out[0]).toContain('<span class="hljs-keyword">class</span>')
})

test('an unknown extension is plain', () => {
  expect(highlightHunk('notes.xyz', lines('+hello'))).toBeNull()
  expect(highlightHunk('Makefile', lines('+all:'))).toBeNull()
})

test('every line of a multi-line comment is coloured as a comment', () => {
  const out = highlightHunk('a.ts', lines('+/* one', '+ two', '+ three */', '+const x = 1'))!
  for (const i of [0, 1, 2]) {
    expect(out[i]).toMatch(/^<span class="hljs-comment">/)
    expect(out[i]).toMatch(/<\/span>$/)
  }
  expect(out[3]).not.toContain('hljs-comment')
})

test('markup in source is escaped', () => {
  const out = highlightHunk('a.ts', lines('+const s = "<img src=x onerror=alert(1)>"'))!
  expect(out[0]).not.toContain('<img')
  expect(out[0]).toContain('&lt;img')
})

test('the same text is highlighted once', () => {
  const spy = vi.spyOn(hljs, 'highlight')
  const rows = lines('+let cached = 1;')
  highlightHunk('a.rs', rows)
  const calls = spy.mock.calls.length
  highlightHunk('a.rs', rows)
  expect(spy.mock.calls.length).toBe(calls)
})
