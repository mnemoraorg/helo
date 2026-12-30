import { describe, expect, it, mock } from "bun:test";

import { createGoogleTokenService } from "@/modules/google/tokens/service";
import type { GoogleAccountRow } from "@/modules/google/tokens/account-store";
import type { GoogleRefreshOutcome } from "@/modules/google/tokens/refresher";

const NOW = 1_700_000_000_000;

function account(overrides: Partial<GoogleAccountRow> = {}): GoogleAccountRow {
  return {
    id: "account_1",
    access_token: "ya29.existing",
    access_token_expires_at: new Date(NOW + 3_600_000),
    refresh_token: "refresh_1",
    ...overrides,
  };
}

function harness({
  row,
  refreshOutcome = {
    ok: true,
    accessToken: "ya29.new",
    expiresInSeconds: 3600,
    refreshToken: null,
  },
}: {
  row: GoogleAccountRow | null;
  refreshOutcome?: GoogleRefreshOutcome;
}) {
  const updates: unknown[] = [];
  const refreshCalls: string[] = [];
  const service = createGoogleTokenService({
    accountStore: {
      findAccount: mock(() => Promise.resolve(row)),
      updateTokens: mock((input: unknown) => {
        updates.push(input);
        return Promise.resolve();
      }),
    },
    refresher: mock((refreshToken: string): Promise<GoogleRefreshOutcome> => {
      refreshCalls.push(refreshToken);
      return Promise.resolve(refreshOutcome);
    }),
    now: () => NOW,
  });

  return { service, updates, refreshCalls };
}

describe("google token service", () => {
  it("returns the stored token when it is fresh", async () => {
    const { service, refreshCalls } = harness({ row: account() });

    const result = await service.getFreshAccessToken("user_1");

    expect(result).toEqual({
      ok: true,
      accessToken: "ya29.existing",
      expiresAt: new Date(NOW + 3_600_000),
    });
    expect(refreshCalls).toEqual([]);
  });

  it("refreshes when the token expires within the buffer", async () => {
    const { service, refreshCalls, updates } = harness({
      row: account({ access_token_expires_at: new Date(NOW + 30_000) }),
    });

    const result = await service.getFreshAccessToken("user_1");

    expect(result.ok).toBe(true);
    if (result.ok) {
      expect(result.accessToken).toBe("ya29.new");
      expect(result.expiresAt).toEqual(new Date(NOW + 3_600_000));
    }
    expect(refreshCalls).toEqual(["refresh_1"]);
    expect(updates).toHaveLength(1);
    expect(updates[0]).toMatchObject({
      accountId: "account_1",
      accessToken: "ya29.new",
      accessTokenExpiresAt: new Date(NOW + 3_600_000),
      refreshToken: "refresh_1",
    });
  });

  it("reuses the token when it expires just outside the buffer", async () => {
    const { service, refreshCalls } = harness({
      row: account({ access_token_expires_at: new Date(NOW + 90_000) }),
    });

    const result = await service.getFreshAccessToken("user_1");

    expect(result.ok).toBe(true);
    expect(refreshCalls).toEqual([]);
  });

  it("persists a rotated refresh token when google returns one", async () => {
    const { service, updates } = harness({
      row: account({ access_token_expires_at: new Date(NOW - 1_000) }),
      refreshOutcome: {
        ok: true,
        accessToken: "ya29.new",
        expiresInSeconds: 3600,
        refreshToken: "refresh_rotated",
      },
    });

    await service.getFreshAccessToken("user_1");

    expect(updates[0]).toMatchObject({ refreshToken: "refresh_rotated" });
  });

  it("treats a missing expiry as expired", async () => {
    const { service, refreshCalls } = harness({
      row: account({ access_token_expires_at: null }),
    });

    await service.getFreshAccessToken("user_1");

    expect(refreshCalls).toEqual(["refresh_1"]);
  });

  it("reports account_not_found without calling google", async () => {
    const { service, refreshCalls } = harness({ row: null });

    const result = await service.getFreshAccessToken("user_missing");

    expect(result).toEqual({ ok: false, reason: "account_not_found" });
    expect(refreshCalls).toEqual([]);
  });

  it("reports no_refresh_token when offline access was never granted", async () => {
    const { service, refreshCalls } = harness({
      row: account({
        access_token_expires_at: new Date(NOW - 1_000),
        refresh_token: null,
      }),
    });

    const result = await service.getFreshAccessToken("user_1");

    expect(result).toEqual({ ok: false, reason: "no_refresh_token" });
    expect(refreshCalls).toEqual([]);
  });

  it("reports refresh_failed when google rejects the refresh", async () => {
    const { service, updates } = harness({
      row: account({ access_token_expires_at: new Date(NOW - 1_000) }),
      refreshOutcome: { ok: false },
    });

    const result = await service.getFreshAccessToken("user_1");

    expect(result).toEqual({ ok: false, reason: "refresh_failed" });
    expect(updates).toEqual([]);
  });
});
