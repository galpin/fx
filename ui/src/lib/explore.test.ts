import { expect, test } from 'vitest'
import { lastChanged, lines, type Message } from './explore'

const explorer = (actions: Message['actions']): Message => ({ from: 'explorer', text: '', actions })
const you: Message = { from: 'you', text: 'drop it' }

test('an add reads with its title', () => {
  expect(lines([explorer([{ tool: 'add_issue', id: 'd1', title: 'Nest sub-issues' }])])).toEqual([[{ mark: '+', title: 'Nest sub-issues' }]])
})

test('a remove takes its title from the earlier add', () => {
  const messages = [explorer([{ tool: 'add_issue', id: 'd1', title: 'Show the floor' }]), you, explorer([{ tool: 'remove_issue', id: 'd1' }])]
  expect(lines(messages)[2]).toEqual([{ mark: '−', title: 'Show the floor' }])
})

test('a move to another list keeps the title under its new id', () => {
  const messages = [
    explorer([
      { tool: 'add_issue', id: 'd1', title: 'Explore again' },
      { tool: 'move_issue', id: 'd1', as: 'l1', position: 0 },
    ]),
    explorer([{ tool: 'edit_issue', id: 'l1' }]),
  ]
  expect(lines(messages)).toEqual([
    [
      { mark: '+', title: 'Explore again' },
      { mark: '↓', title: 'Explore again', detail: 'now first' },
    ],
    [{ mark: '✎', title: 'Explore again' }],
  ])
})

test('a move reads its ordinal, or last with no position', () => {
  const moves = lines([
    explorer([
      { tool: 'move_issue', id: 'd1', position: 1 },
      { tool: 'move_issue', id: 'd2' },
      { tool: 'move_issue', id: 'd3', position: 20 },
    ]),
  ])[0]
  expect(moves.map((l) => l.detail)).toEqual(['now second', 'now last', 'now 21st'])
})

test('an edit with a new title shows it, and later actions use it', () => {
  const messages = [
    explorer([{ tool: 'add_issue', id: 'd1', title: 'Old' }]),
    explorer([
      { tool: 'edit_issue', id: 'd1', title: 'New' },
      { tool: 'remove_issue', id: 'd1' },
    ]),
  ]
  expect(lines(messages)[1]).toEqual([
    { mark: '✎', title: 'New' },
    { mark: '−', title: 'New' },
  ])
})

test('an id with no known title shows the id, and set_outline shows nothing', () => {
  expect(lines([explorer([{ tool: 'remove_issue', id: 'd9' }, { tool: 'set_outline' }])])).toEqual([[{ mark: '−', title: 'd9' }]])
})

test('the last changed draft is the latest add, move or edit', () => {
  const messages = [
    explorer([{ tool: 'add_issue', id: 'd1' }]),
    explorer([
      { tool: 'add_issue', id: 'd2' },
      { tool: 'remove_issue', id: 'd2' },
      { tool: 'move_issue', id: 'd1', as: 'd3' },
    ]),
  ]
  expect(lastChanged(messages)).toBe('d3')
  expect(lastChanged([])).toBeNull()
})
