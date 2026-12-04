import express, { type Application, type Request, type Response } from "express";
import { chatRouter } from "@/routes/chat.route.js";
import { globalErrorHandler } from "@/middleware/errorHandler.middleware.js";
import { logger } from "@/lib/logger.js";

const app: Application = express();

app.use(express.json({ limit: "4mb" }));

// Health check (no streaming).
app.get("/health", (_req: Request, res: Response) => {
  res.status(200).json({ status: "ok", timestamp: new Date().toISOString() });
});

app.use("/", chatRouter);

app.use(globalErrorHandler);

logger.info("Express app initialised", { nodeEnv: process.env.NODE_ENV });

export { app };
