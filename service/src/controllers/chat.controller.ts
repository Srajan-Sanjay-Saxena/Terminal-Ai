import type { Response } from "express";
import { streamText } from "ai";
import { catchAsync, type VerifiedRequest } from "zodex-axon/core";
import { model } from "@/model.js";
import { logger } from "@/lib/logger.js";
import type { ChatRequestType } from "@/schemas/chat.schema.js";

/** One frame of the SSE stream sent to the Rust client. */
type SseEvent =
  | { type: "delta"; text: string }
  | { type: "done"; finishReason: string }
  | { type: "error"; message: string };

/** Write one SSE frame: `data: {json}\n\n`. */
function send(res: Response, event: SseEvent): void {
  res.write(`data: ${JSON.stringify(event)}\n\n`);
}

/**
 * POST /chat — stream a model response as Server-Sent Events.
 *
 * The body is validated upstream by `RequestGuardMiddleware`, so `validatedData`
 * is already typed and safe here. Emits `delta` frames as tokens arrive, a final
 * `done`, or a single `error` frame on failure. Closing the connection aborts
 * the in-flight generation.
 */
const handleChat = catchAsync(
  async (req: VerifiedRequest<{ body: ChatRequestType }>, res: Response) => {
    const { model: modelId, messages } = req.validatedData;

    // Open the SSE stream.
    res.writeHead(200, {
      "Content-Type": "text/event-stream",
      "Cache-Control": "no-cache",
      Connection: "keep-alive",
    });

    // Stop generating if the client (Rust) disconnects. Use the response's
    // `close` event; the request's fires as soon as the body is read.
    const abort = new AbortController();
    res.on("close", () => abort.abort());

    logger.debug("chat stream started", {
      model: modelId,
      messages: messages.length,
    });

    try {
      const result = streamText({
        model: model(modelId),
        messages,
        abortSignal: abort.signal,
      });

      // fullStream surfaces deltas, errors and the finish event explicitly;
      // in the AI SDK, errors are not thrown from the plain text stream.
      for await (const part of result.fullStream) {
        if (part.type === "text-delta") {
          send(res, { type: "delta", text: part.textDelta });
        } else if (part.type === "error") {
          const message =
            part.error instanceof Error ? part.error.message : String(part.error);
          logger.error("chat stream error", { model: modelId, error: message });
          if (!abort.signal.aborted) send(res, { type: "error", message });
        } else if (part.type === "finish") {
          send(res, { type: "done", finishReason: part.finishReason });
        }
      }
    } catch (error) {
      // Headers are already sent, so report the failure as an SSE frame rather
      // than letting it propagate to the (JSON) global error handler.
      const message = error instanceof Error ? error.message : String(error);
      logger.error("chat handler failed", {
        model: modelId,
        error: message,
        stack: error instanceof Error ? error.stack : undefined,
      });
      if (!abort.signal.aborted) send(res, { type: "error", message });
    } finally {
      res.end();
    }
  },
);

export { handleChat };
