import type { ErrorRequestHandler } from "express";
import { globalErrorHandler as zodexErrorHandler } from "zodex-axon/errors";
import { logger } from "@/lib/logger.js";

/**
 * Logs the error with request context, then delegates the response to
 * zodex-axon's handler (which maps validation and known errors to the right
 * status and body). Streaming errors are handled inside the chat controller,
 * so anything reaching here has not yet sent response headers.
 */
const globalErrorHandler: ErrorRequestHandler = (err, req, res, next) => {
  const statusCode = err?.statusCode ?? err?.status ?? 500;

  logger.error("request failed", {
    statusCode,
    method: req.method,
    path: req.path,
    error: err instanceof Error ? err.message : String(err),
    stack: statusCode >= 500 && err instanceof Error ? err.stack : undefined,
  });

  return zodexErrorHandler(err, req, res, next);
};

export { globalErrorHandler };
