import type { JSX, ReactNode } from "react";

import { MailSidebar } from "@/components/shared/_sidebar/mail-sidebar";

export default function DashboardLayout({
  children,
}: Readonly<{ children: ReactNode }>): JSX.Element {
  return (
    <div className="flex min-h-svh">
      <MailSidebar />
      <div className="flex min-w-0 flex-1 flex-col">{children}</div>
    </div>
  );
}
