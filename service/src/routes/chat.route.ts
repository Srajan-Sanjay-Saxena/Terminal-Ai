import { Router, type Router as ExpressRouter } from "express";
import { handleChat } from "@/controllers/chat.controller.js";

const chatRouter: ExpressRouter = Router();

chatRouter.post("/chat", handleChat);

export { chatRouter };
