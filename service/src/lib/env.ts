import { createEnv } from "@t3-oss/env-core";
import { z } from "zod";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

// ═══════════════════════════════════════════════════════════════════
// EARLY ENV LOADING
// Load the local .env before validation. Only keys not already present in
// the process environment are set, so real env vars always win.
// ═══════════════════════════════════════════════════════════════════
function loadEnvFile(filePath: string): number {
  if (!existsSync(filePath)) return 0;

  let loaded = 0;
  for (const line of readFileSync(filePath, "utf-8").split("\n")) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("#")) continue;

    const eq = trimmed.indexOf("=");
    if (eq === -1) continue;

    const key = trimmed.slice(0, eq).trim();
    let value = trimmed.slice(eq + 1).trim();
    if (
      (value.startsWith('"') && value.endsWith('"')) ||
      (value.startsWith("'") && value.endsWith("'"))
    ) {
      value = value.slice(1, -1);
    }

    if (!(key in process.env)) {
      process.env[key] = value;
      loaded++;
    }
  }
  return loaded;
}

loadEnvFile(join(process.cwd(), ".env"));

/**
 * Validated environment configuration. Uses an OpenAI-compatible API
 * (e.g. OpenRouter), so one client reaches Claude, Gemini and GPT by model id.
 */
const env = createEnv({
  server: {
    LLM_BASE_URL: z.string().url("LLM_BASE_URL must be a valid URL"),
    LLM_API_KEY: z.string().min(1, "LLM_API_KEY is required"),
    PORT: z.coerce
      .number()
      .int("PORT must be an integer")
      .positive("PORT must be positive")
      .default(8787),
    NODE_ENV: z
      .enum(["development", "test", "production"])
      .default("development"),
  },
  runtimeEnv: process.env,
});

export { env };
