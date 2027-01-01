---
description: "Helo frontend data-access architecture: the api/ and hooks/ layers every client-facing app uses"
trigger: glob
globs: "apps/app/**"
---

# Frontend data-access rules

Every client-facing application in this repository — `apps/app/` today, any future frontend — accesses backend data through the same three-layer architecture, adapted from pokeon's proven shape. Components never call endpoints directly, and endpoint code never knows React exists.

```text
apps/<frontend>/
├── api/                       # Endpoint mechanics. No React, no hooks, no JSX.
│   ├── client.ts              #   Shared requestJson helper + ApiError carrying status
│   ├── auth/                  #   Identity operations (see the auth exception below)
│   └── <domain>/              #   One directory per API resource domain
│       ├── _types.ts          #   Response and input types for the domain
│       ├── get-all-<things>.ts #  One file per operation, verb-named
│       ├── get-<thing>.ts     #   (collection vs single — see the naming rule below)
│       ├── create-<thing>.ts
│       └── _index.ts          #   Barrel re-exporting operations and types
├── hooks/api/<domain>/        # React binding. TanStack Query lives here and only here.
│   ├── use-get-all-<things>.ts #  Query hook + its exported query-key factory
│   ├── use-create-<thing>.ts  #   Mutation hook owning its invalidation
│   └── _index.ts              #   Barrel re-exporting hooks and key factories
└── components/                # Consume hooks only. Never import from api/ endpoints.
```

This tree documents placement, not a checklist. Add a directory with its first real file; do not create empty domain or hooks directories for symmetry.

## Layer contracts

**`api/` — endpoint mechanics.** Plain async functions that know URLs, methods, and payload shapes — nothing else. Shared transport concerns live in `api/client.ts`: a `requestJson` helper that sends credentials and JSON headers, and an `ApiError` class carrying the HTTP status so callers can distinguish 401 from 500. Operations are verb-named, one per file, grouped into domain directories (`api/conversations/`). **Collection getters are `get-all-<things>`** (`getAllConversations`) — never `list-`, and never bare `get-<things>`, which differs from the single getter `get<Thing>` by one letter and misreads constantly. The distinction is the point: `getAllConversations` and `getConversation` can be told apart at a glance. Types live in the domain's `_types.ts`; the `_index.ts` barrel is the only import path consumers use.

**`hooks/api/` — React binding.** Every server-state read is a `useQuery` hook; every write is a `useMutation` hook. Hooks are thin: they bind one endpoint operation to TanStack Query and own nothing else. **Hook names mirror their endpoint operations exactly, including the verb** — `useGetAllConversations` binds `getAllConversations`, `useGetConversation` binds `getConversation`, `useCreateConversation` binds `createConversation`. The `get` is never dropped: exact mirroring means the whole chain — operation, hook, key — is derivable mechanically with zero judgment, which is worth more than the brevity of omitting it. Query-key factories follow suit: `getAllConversationsQueryKey` beside `getConversationQueryKey`. Each query hook exports its query-key factory alongside itself:

```ts
export const getConversationQueryKey = (id: string) => ["conversations", id] as const

export function useGetConversation(id: string) {
  return useQuery({
    queryKey: getConversationQueryKey(id),
    queryFn: () => getConversation(id),
  })
}
```

Key factories are exported because mutation hooks must invalidate them — keys never appear as string literals scattered across files. Mutation hooks own their invalidation in `onSuccess`, using the factories of every affected query.

**Components — hooks only.** Components import from `hooks/api/<domain>/_index` and nothing lower. They do not import endpoint functions, do not construct query keys, and do not call `fetch`. If a component needs data in a shape no hook provides, the hook is missing — write it — rather than reaching around the layer.

## The auth exception

`api/auth/` is organized by provider because identity operations are provider-specific, but the BetterAuth client instance in `api/auth/client.ts` is provider-agnostic infrastructure: sessions, sign-out, and every OAuth provider multiplex through the same instance. Provider directories (`api/auth/google/`) hold only what truly differs per provider — the sign-in operation. Do not create per-provider clients, and do not force the BetterAuth client into the `requestJson` shape; it is a different mechanism.

## Recipes

**Adding a read endpoint:**

1. `api/<domain>/get-all-<things>.ts` (collection) or `get-<thing>.ts` (single) — the async function, types into `_types.ts`, export both via `_index.ts`.
2. `hooks/api/<domain>/use-get-all-<things>.ts` / `use-get-<thing>.ts` — query hook plus exported key factory, exported via `_index.ts`.
3. Consume the hook in the component. Done — do not also export the raw endpoint "just in case".

**Adding a write endpoint:**

1. `api/<domain>/create-<thing>.ts` as above.
2. `hooks/api/<domain>/use-create-<thing>.ts` — a `useMutation` whose `onSuccess` invalidates every affected query key through their factories, exported via `_index.ts`.
3. Components receive mutation state (`isPending`, `error`) from the hook; they never catch endpoint errors themselves.

## Why this shape is non-negotiable

The layers exist so that server-state discipline has exactly one home. Caching, deduping, staleness, and invalidation are the hardest parts of a data layer; confining them to `hooks/api/` means they are solved once per endpoint instead of once per component. A component that imports endpoints directly bypasses the cache contract and must be rewritten on review.
