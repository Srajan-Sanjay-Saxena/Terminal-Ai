import { Router, type Router as ExpressRouter } from "express";
import { RequestGuardMiddleware } from "zodex-axon/core";
import { handleChat } from "@/controllers/chat.controller.js";
import { ChatRequestSchema } from "@/schemas/chat.schema.js";

const chatRouter: ExpressRouter = Router();

chatRouter.post(
  "/chat",
  RequestGuardMiddleware({ body: ChatRequestSchema }),
  handleChat,
);

export { chatRouter };
