import type { MiddlewareHandler } from "hono";

const REQUEST_ID_PATTERN = /^[A-Za-z0-9_-]{8,64}$/;

export function generateRequestId(): string {
  return crypto.randomUUID().replace(/-/g, "");
}

export const requestContext: MiddlewareHandler = async (context, next) => {
  const incoming = context.req.header("x-request-id");
  const requestId =
    incoming && REQUEST_ID_PATTERN.test(incoming)
      ? incoming
      : generateRequestId();
  context.set("requestId", requestId);
  context.header("x-request-id", requestId);
  await next();
};
