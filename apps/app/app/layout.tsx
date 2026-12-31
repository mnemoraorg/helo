import "./globals.css";

import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "Helo",
  description: "Self-hostable AI-native helpdesk",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en">
      <body className="min-h-svh bg-neutral-50 font-sans text-neutral-900 antialiased">
        {children}
      </body>
    </html>
  );
}
