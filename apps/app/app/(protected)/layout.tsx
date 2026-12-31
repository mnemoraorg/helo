import type { JSX, ReactNode } from "react";

import { SessionGate } from "@/components/shared/_utils/session-gate";

export default function ProtectedLayout({
  children,
}: Readonly<{ children: ReactNode }>): JSX.Element {
  return <SessionGate>{children}</SessionGate>;
}
