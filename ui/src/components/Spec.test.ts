import { expect, test } from 'vitest'
import { tasks } from '@/components/Spec'

test('counts ticked tasks of the total', () => {
  expect(tasks('- [x] 1.1 a\n- [ ] 1.2 b\n* [X] c\n')).toBe('2/3')
  expect(tasks('plain text')).toBe('')
})
