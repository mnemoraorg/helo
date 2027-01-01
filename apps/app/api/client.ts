import { env } from "@/lib/env"

export interface ApiErrorItem {
  code: string
  message: string
}

export interface PaginationMeta {
  items: number
  limit: number
  has_next: boolean
  next_cursor?: string
}

export interface Envelope<T> {
  data: T
  errors: ApiErrorItem[]
  pagination?: PaginationMeta
}

export class ApiError extends Error {
  status: number
  errors: ApiErrorItem[]

  constructor(status: number, message: string, errors: ApiErrorItem[] = []) {
    super(message)
    this.name = "ApiError"
    this.status = status
    this.errors = errors
  }

  /** The machine-readable code of the first error, when the server sent one. */
  get code(): string | undefined {
    return this.errors[0]?.code
  }
}

export function getApiBaseUrl(): string {
  return env.apiUrl.replace(/\/$/, "")
}

/**
 * Speaks the uniform envelope: every API resource answers
 * `{ data, errors, pagination? }`. Transport errors throw ApiError
 * carrying the server's machine-readable error codes; the payload
 * unwrap is each endpoint's own decision, since collection endpoints
 * need the pagination metadata while single-resource ones do not.
 */
export async function requestJson<T>(path: string, init: RequestInit = {}): Promise<Envelope<T>> {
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
    const body = (await response.json().catch(() => null)) as {
      errors?: ApiErrorItem[]
    } | null
    const errors = body?.errors ?? []
    throw new ApiError(
      response.status,
      errors[0]?.message ?? `API returned ${response.status}`,
      errors,
    )
  }
  return (await response.json()) as Envelope<T>
}
