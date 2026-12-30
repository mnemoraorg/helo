import { z } from "zod";

import { loadConfig } from "@lib/load-config";
import type { Environment, InternalConfig } from "@config/_types";
import { environment } from "@config/env";

const internalSchema = z.object({
  INTERNAL_SERVICE_SECRET: z.string().trim().min(1).optional(),
});

export function loadInternalConfig(
  env: Environment = environment,
): InternalConfig {
  const values = loadConfig(internalSchema, env);

  return {
    serviceSecret: values.INTERNAL_SERVICE_SECRET || undefined,
  };
}
