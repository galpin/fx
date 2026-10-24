export const token = () => new URLSearchParams(location.search).get('t') ?? ''

export async function api<T = unknown>(path: string, method = 'GET', body?: unknown): Promise<T> {
  const response = await fetch(`/api/${path}`, {
    method,
    headers: { 'X-Fx-Token': token() },
    body: body === undefined ? undefined : JSON.stringify(body),
  })
  if (!response.ok) {
    const error = await response.json().catch(() => ({}))
    throw new Error(error.error ?? `${path}: ${response.status}`)
  }
  return response.json()
}
