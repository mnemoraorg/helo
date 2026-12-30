import type { MiddlewareHandler } from "hono";

export const accessLog: MiddlewareHandler = async (context, next) => {
  const startedAt = performance.now();
  await next();

  const status = context.res.status;
  const requestId = (context.get("requestId") as string | undefined) ?? "-";
  const method = context.req.method;
  const path = new URL(context.req.url).pathname;
  const durationMs = (performance.now() - startedAt).toFixed(1);
  const level = status >= 500 ? "ERROR" : status >= 400 ? "WARNING" : "INFO";

  console.log(
    `${level} helo.auth.access request_id=${requestId} method=${method} path=${path} status=${status} duration_ms=${durationMs}`,
  );
};
