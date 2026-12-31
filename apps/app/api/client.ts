import { env } from "@/lib/env"

export class ApiError extends Error {
  status: number

  constructor(status: number, message: string) {
    super(message)
    this.name = "ApiError"
    this.status = status
  }
}

export function getApiBaseUrl(): string {
  return env.apiUrl.replace(/\/$/, "")
}

export async function requestJson<T>(path: string, init: RequestInit = {}): Promise<T> {
  const url = `${getApiBaseUrl()}${path.startsWith("/") ? path : `/${path}`}`
  const response = await fetch(url, {
    credentials: "include",
    headers: {
      Accept: "application/json",
      ...(init.body ? { "Content-Type": "application/json" } : {}),
      ...init.headers,
    },
    ...init,
  })

  if (!response.ok) {
    throw new ApiError(response.status, `API returned ${response.status}`)
  }
  return (await response.json()) as T
}
