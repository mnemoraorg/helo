import type { Metadata } from "next";
import type { JSX } from "react";

export const metadata: Metadata = {
  title: "Inbox",
};

export default function Home(): JSX.Element {
  return (
    <main className="flex flex-1 items-center justify-center p-8">
      <p className="text-sm text-muted-foreground">
        Select a conversation to read.
      </p>
    </main>
  );
}
