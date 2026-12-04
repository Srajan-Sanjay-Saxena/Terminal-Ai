import { createOpenAI } from "@ai-sdk/openai";
import type { LanguageModel } from "ai";
import { env } from "@/lib/env.js";

/**
 * One OpenAI-compatible client. The model id is chosen per request, so a
 * single client reaches Claude, Gemini and GPT (through OpenRouter).
 */
const client = createOpenAI({
  apiKey: env.LLM_API_KEY,
  baseURL: env.LLM_BASE_URL,
});

/** Build a language model for the given id, e.g. "anthropic/claude-3.5-sonnet". */
function model(id: string): LanguageModel {
  return client(id);
}

export { model };
