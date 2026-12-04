import winston from "winston";

const SERVICE_NAME = "terminal-ai-service";

/**
 * Human-readable, colorised console format for local use. `service` is dropped
 * from the printed metadata since it is constant for this process.
 */
const consoleFormat = winston.format.combine(
  winston.format.colorize({ all: true }),
  winston.format.timestamp({ format: "HH:mm:ss" }),
  winston.format.printf(({ timestamp, level, message, service: _service, ...meta }) => {
    const rest = Object.keys(meta).length ? ` ${JSON.stringify(meta)}` : "";
    return `[${timestamp}] ${level}: ${message}${rest}`;
  }),
);

/**
 * Process-wide structured logger. Call with a message and a context object,
 * e.g. `logger.info("HTTP server listening", { port })`.
 */
const logger = winston.createLogger({
  level: process.env.NODE_ENV === "production" ? "info" : "debug",
  defaultMeta: { service: SERVICE_NAME },
  transports: [new winston.transports.Console({ format: consoleFormat })],
  exitOnError: false,
});

export { logger };
