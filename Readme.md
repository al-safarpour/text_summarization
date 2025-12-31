# Document Summarization API

A minimal HTTP service that exposes a document summarization endpoint backed by OpenAI API call.  
---

## Tech Stack

- Rust (stable)
- Tokio (async runtime)
- Axum (HTTP framework)
- Reqwest (HTTP client)
- Serde (JSON)
- Tracing / tower-http (logging & tracing)

---

## Quick Start

### 1)Prerequisites
- Rust toolchain installed (stable)
- An OpenAI API key available as an environment variable

### 2)Configuration

Set environment variables (recommended via `.env`):

| Variable | Required | Default | Description |
|---------|----------|---------|-------------|
| `OPENAI_API_KEY` | ✅ | - | OpenAI API key |
| `OPENAI_MODEL` | ❌ | `gpt-4o-mini` | OpenAI model name |
| `OPENAI_BASE_URL` | ❌ | `https://api.openai.com` | Base URL (useful for proxies) |
| `OPENAI_TIMEOUT_SECS` | ❌ | `15` | Timeout for upstream OpenAI request |
| `HOST` | ❌ | `0.0.0.0` | Bind IP address |
| `PORT` | ❌ | `3000` | Bind port |
| `MAX_INPUT_CHARS` | ❌ | `50000` | Maximum input document size |
| `DEFAULT_MAX_WORDS` | ❌ | `140` | Default target word limit |

---

## Running the Service

### 1) Create `.env`
Edit .env and set your key
example .env file:
HOST=127.0.0.1
PORT=3000
OPENAI_API_KEY="""APIKEY""".
OPENAI_MODEL=gpt-4o-mini
OPENAI_TIMEOUT_SECS=15

### 2) Start the server
cargo run

## API Usage Examples

### 1) Health Check
curl -s http://127.0.0.1:3000/health

Response:
{"status":"ok"}

### 2) Summarize (Bullet Style)
curl -v -X POST 'http://127.0.0.1:3000/summarize'   -H 'Content-Type: application/json'   -d '{"document":"The James Webb Space Telescope observes the universe primarily in infrared light, allowing it to see through cosmic dust and study very distant galaxies. One of its goals is to analyze the atmospheres of exoplanets by measuring how starlight changes as a planet passes in front of its star. These measurements can reveal the presence of molecules such as water vapor, carbon dioxide, and methane. The telescope also helps asalso helps astronomers understand how stars and planetary systems form in dusty regions of space.","style":"bullet","max_words":90}'


### 3) Summarize (Paragraph Style)
curl -i -X POST 'http://127.0.0.1:3000/summarize' \
  -H 'Content-Type: application/json' \
  -d '{
    "document": "Honey bees communicate food locations using the waggle dance, a movement pattern performed inside the hive. The direction of the dance indicates the angle relative to the sun, while the duration conveys distance. This system allows a colony to efficiently direct foragers to nectar sources, especially when resources are scattered. Environmental factors like wind and terrain can affect flight time, but the dance provides a reliable shared reference for navigation.",
    "style": "paragraph",
    "max_words": 80
  }'

## Error Handling

- 400: invalid request (empty document, invalid parameters)

- 502: OpenAI upstream error (non-2xx response, unexpected response format)

- 504: OpenAI request timed out

- 500: server misconfiguration or internal error
