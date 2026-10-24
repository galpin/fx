import { expect, test } from 'vitest'
import { repoUrl } from './repo'

test('a github.com repo links to its GitHub page', () => {
  expect(repoUrl('galpin/factory')).toBe('https://github.com/galpin/factory')
})

test('a repo on another host links to that host', () => {
  expect(repoUrl('git.example.com/acme/widgets')).toBe('https://git.example.com/acme/widgets')
})

test('an empty or unexpected repo name has no link', () => {
  expect(repoUrl('')).toBeUndefined()
  expect(repoUrl('factory')).toBeUndefined()
})
