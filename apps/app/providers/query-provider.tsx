"use client"

import type * as React from "react"
import { useState } from "react"

import { QueryClient, QueryClientProvider } from "@tanstack/react-query"

export function QueryProvider({
  children,
}: Readonly<{ children: React.ReactNode }>): React.ReactElement {
  const [client] = useState(
    () =>
      new QueryClient({
        defaultOptions: {
          queries: {
            staleTime: 30_000,
            retry: 1,
          },
        },
      }),
  )

  return <QueryClientProvider client={client}>{children}</QueryClientProvider>
}
