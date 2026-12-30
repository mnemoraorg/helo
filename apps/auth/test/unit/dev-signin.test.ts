import { describe, expect, it } from "bun:test";

import { createApp } from "@/app";

const cors = {
  allowedHeaders: ["Content-Type", "Authorization"],
  allowedMethods: ["GET", "POST", "OPTIONS"],
  allowedOrigins: ["http://localhost:3000"],
  allowCredentials: true,
  exposedHeaders: [],
};

const authHandler = () => new Response(null, { status: 404 });

function request(app: ReturnType<typeof createApp>, path: string) {
  return app.fetch(new Request(`http://localhost${path}`));
}

describe("dev sign-in page", () => {
  it("serves the page when dev tools are enabled", async () => {
    const app = createApp({ cors, authHandler, devTools: true });
    const response = await request(app, "/dev/sign-in");
    expect(response.status).toBe(200);
    expect(response.headers.get("content-type")).toContain("text/html");
    expect(await response.text()).toContain("Continue with Google");
  });

  it("returns 404 when dev tools are disabled", async () => {
    const app = createApp({ cors, authHandler });
    const response = await request(app, "/dev/sign-in");
    expect(response.status).toBe(404);
  });

  it("returns 404 by default when the flag is omitted", async () => {
    const app = createApp({ cors, authHandler, internal: undefined });
    const response = await request(app, "/dev/sign-in");
    expect(response.status).toBe(404);
  });
});
