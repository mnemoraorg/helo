"use client";

import type * as React from "react";
import { useRouter } from "next/navigation";

import { authClient, signOut } from "@/api/auth/client";

import { Avatar } from "@repo/ui-w/shared/avatar/avatar";
import { AvatarFallback } from "@repo/ui-w/shared/avatar/avatar-fallback";
import { AvatarImage } from "@repo/ui-w/shared/avatar/avatar-image";
import { Menu } from "@repo/ui-w/shared/menu/menu";
import { MenuItem } from "@repo/ui-w/shared/menu/menu-item";
import { MenuPopup } from "@repo/ui-w/shared/menu/menu-popup";
import { MenuSeparator } from "@repo/ui-w/shared/menu/menu-separator";
import { MenuTrigger } from "@repo/ui-w/shared/menu/menu-trigger";

export function UserMenu(): React.ReactElement {
  const router = useRouter();
  const { data: session } = authClient.useSession();

  const user = session?.user;
  const displayName = user?.name?.trim() || user?.email?.trim() || "…";
  const initial = displayName.charAt(0).toUpperCase() || "?";
  const email = user?.email?.trim() ?? "";

  async function handleSignOut(): Promise<void> {
    await signOut();
    router.replace("/login");
  }

  return (
    <Menu>
      <MenuTrigger
        aria-label="Account menu"
        className="flex aspect-square size-8 items-center justify-center rounded-lg transition-colors hover:bg-sidebar-accent"
      >
        <Avatar aria-hidden="true" className="size-8">
          {user?.image ? <AvatarImage alt="" src={user.image} /> : null}
          <AvatarFallback>{initial}</AvatarFallback>
        </Avatar>
      </MenuTrigger>
      <MenuPopup align="end" side="right" sideOffset={8}>
        <div className="px-2 py-2">
          <div className="truncate text-sm font-medium">{displayName}</div>
          <div className="truncate text-xs text-muted-foreground">{email}</div>
        </div>
        <MenuSeparator />
        <MenuItem onClick={() => void handleSignOut()}>Sign out</MenuItem>
      </MenuPopup>
    </Menu>
  );
}
