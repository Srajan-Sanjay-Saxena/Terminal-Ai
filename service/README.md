# terminal-ai-service

AI sidecar for Terminal-AI. The Rust CLI stays responsible for the UI and
speed; this TypeScript service talks to the model providers through the
[Vercel AI SDK](https://sdk.vercel.ai) and streams responses back over SSE.

## Setup

```bash
pnpm install
cp .env.example .env   # then fill in LLM_API_KEY
```

`.env`:

```
LLM_BASE_URL=https://openrouter.ai/api/v1   # OpenAI-compatible endpoint
LLM_API_KEY=sk-or-...                        # your key
PORT=8787
```

OpenRouter is OpenAI-compatible and reaches Claude, Gemini and GPT by model id,
so one client serves the whole Models menu.

## Run

```bash
pnpm dev     # watch mode
pnpm start   # one-off
```

## API

### `GET /health`

```json
{ "ok": true }
```

### `POST /chat`

Request:

```json
{
  "model": "anthropic/claude-3.5-sonnet",
  "messages": [{ "role": "user", "content": "hello" }]
}
```

Response: `text/event-stream`, one JSON object per `data:` frame.

```
data: {"type":"delta","text":"Hel"}
data: {"type":"delta","text":"lo"}
data: {"type":"done","finishReason":"stop"}
```

On failure a single error frame is sent instead:

```
data: {"type":"error","message":"..."}
```

Closing the connection aborts the in-flight generation.
