export const env = {
  authUrl: process.env.NEXT_PUBLIC_AUTH_SERVICE_URL ?? "http://localhost:50081",
  apiUrl: process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:50080",
} as const;
