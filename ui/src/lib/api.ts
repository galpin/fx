const token = new URLSearchParams(location.search).get('t') ?? ''

export async function api<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(`/api/${path}`, {
    ...init,
    headers: { 'X-Fx-Token': token, 'Content-Type': 'application/json', ...init?.headers },
  })
  if (!response.ok) throw new Error(`${path}: ${response.status}`)
  return response.json()
}
