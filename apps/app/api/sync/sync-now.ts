import { requestJson } from "@/api/client"

export async function syncNow(): Promise<void> {
  await requestJson("/api/v1/sync", { method: "POST" })
}
