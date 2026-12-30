import { z } from "zod";

import { loadConfig } from "@lib/load-config";
import type { ApplicationConfig, Environment } from "@config/_types";
import { environment } from "@config/env";

const applicationSchema = z.object({
  PORT: z.coerce.number().int().min(1).max(65535).default(50081),
  ENVIRONMENT: z
    .enum(["development", "staging", "production"])
    .default("development"),
});

export function loadApplicationConfig(
  env: Environment = environment,
): ApplicationConfig {
  const values = loadConfig(applicationSchema, env);

  return {
    environment: values.ENVIRONMENT,
    port: values.PORT,
  };
}
