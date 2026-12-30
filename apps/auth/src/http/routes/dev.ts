import type { Hono } from "hono";

const SIGN_IN_PAGE = `<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <title>helo auth — dev sign-in</title>
    <style>
      body { font-family: system-ui, sans-serif; max-width: 32rem; margin: 4rem auto; padding: 0 1rem; }
      button { padding: 0.6rem 1.2rem; font-size: 1rem; cursor: pointer; }
      #status { margin-top: 1.5rem; white-space: pre-wrap; font-family: monospace; font-size: 0.85rem; }
    </style>
  </head>
  <body>
    <h1>helo auth — dev sign-in</h1>
    <p>Development helper. Starts a Google sign-in flow against this auth service.</p>
    <button id="signin">Continue with Google</button>
    <div id="status"></div>
    <script>
      const status = document.getElementById("status");
      document.getElementById("signin").addEventListener("click", async () => {
        status.textContent = "starting…";
        const response = await fetch("/api/v1/auth/sign-in/social", {
          method: "POST",
          credentials: "include",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            provider: "google",
            callbackURL: window.location.origin + "/dev/sign-in",
          }),
        });
        const data = await response.json();
        if (data.url) {
          window.location.assign(data.url);
        } else {
          status.textContent = "unexpected response:\\n" + JSON.stringify(data, null, 2);
        }
      });
      (async () => {
        const session = await fetch("/api/v1/auth/get-session", { credentials: "include" });
        const body = await session.json();
        if (body && body.user) {
          status.textContent = "signed in as " + (body.user.email || body.user.id);
        }
      })();
    </script>
  </body>
</html>
`;

export function registerDevRoutes(app: Hono): void {
  app.get("/dev/sign-in", (context) => context.html(SIGN_IN_PAGE));
}
