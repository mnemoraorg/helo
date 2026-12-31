import "@repo/ui-w/styles/globals.css"

import type { Metadata } from "next"
import type { JSX } from "react"

import { createMetadata } from "@repo/metadata"
import { ThemeProvider } from "@repo/ui-w/providers/theme-provider"
import { ToastProvider } from "@repo/ui-w/providers/toast-provider"
import { TooltipProvider } from "@repo/ui-w/providers/tooltip-provider"

import { QueryProvider } from "@/components/providers/query-provider"

export const metadata: Metadata = createMetadata({
  name: "Helo",
})

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode
}>): JSX.Element {
  return (
    <html lang="en" suppressHydrationWarning>
      <body className="overflow-x-hidden font-sans tracking-tight antialiased">
        <ThemeProvider
          attribute="class"
          defaultTheme="light"
          enableSystem
          disableTransitionOnChange
        >
          <ToastProvider position="bottom-left">
            <QueryProvider>
              <TooltipProvider delay={0}>
                <div className="relative min-h-svh w-full overflow-x-hidden">{children}</div>
              </TooltipProvider>
            </QueryProvider>
          </ToastProvider>
        </ThemeProvider>
      </body>
    </html>
  )
}
