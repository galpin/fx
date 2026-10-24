export function repoUrl(repo: string): string | undefined {
  const parts = repo.split('/')
  if (parts.length === 2) return `https://github.com/${repo}`
  if (parts.length === 3) return `https://${repo}`
  return undefined
}
