import { z } from "zod";

import { loadConfig } from "@lib/load-config";
import type { Environment, GoogleConfig } from "@config/_types";
import { environment } from "@config/env";

const googleSchema = z.object({
  GOOGLE_CLIENT_ID: z.string().trim().min(1),
  GOOGLE_CLIENT_SECRET: z.string().trim().min(1),
});

export function loadGoogleConfig(env: Environment = environment): GoogleConfig {
  const values = loadConfig(googleSchema, env);

  return {
    clientId: values.GOOGLE_CLIENT_ID,
    clientSecret: values.GOOGLE_CLIENT_SECRET,
  };
}
