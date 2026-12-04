import { z } from "zod";

/** Body of `POST /chat`. */
const ChatRequestSchema = z.object({
  model: z.string().min(1, "model is required"),
  messages: z
    .array(
      z.object({
        role: z.enum(["system", "user", "assistant"]),
        content: z.string(),
      }),
    )
    .min(1, "at least one message is required"),
});

type ChatRequestType = z.infer<typeof ChatRequestSchema>;

export { ChatRequestSchema };
export type { ChatRequestType };
