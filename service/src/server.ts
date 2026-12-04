import http from "node:http";
import { app } from "@/app.js";
import { env } from "@/lib/env.js";
import { logger } from "@/lib/logger.js";

const httpServer = http.createServer(app);

// ═══════════════════════════════════════════════════════════════════
// HTTP SERVER TIMEOUTS
// keepAliveTimeout slightly above any upstream proxy idle timeout;
// headersTimeout must be greater than keepAliveTimeout.
// ═══════════════════════════════════════════════════════════════════
httpServer.keepAliveTimeout = 65000;
httpServer.headersTimeout = 66000;

/** Start listening and wire graceful shutdown. */
function startServer(): Promise<http.Server> {
  const shutdown = (signal: string): void => {
    logger.info("shutting down", { signal });
    httpServer.close(() => process.exit(0));
  };
  process.on("SIGTERM", () => shutdown("SIGTERM"));
  process.on("SIGINT", () => shutdown("SIGINT"));

  return new Promise((resolve) => {
    httpServer.listen(env.PORT, () => {
      logger.info("HTTP server listening", {
        port: env.PORT,
        health: "GET /health",
        chat: "POST /chat",
      });
      resolve(httpServer);
    });
  });
}

await startServer();
