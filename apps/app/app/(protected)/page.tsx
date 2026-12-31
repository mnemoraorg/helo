import type { Metadata } from "next";
import type { JSX } from "react";

import { ConversationList } from "@/components/pages/inbox/_list/conversation-list";

export const metadata: Metadata = {
  title: "Inbox",
};

export default function Home(): JSX.Element {
  return (
    <main className="mx-auto max-w-3xl px-6 py-8">
      <ConversationList />
    </main>
  );
}
