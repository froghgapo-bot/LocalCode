# LocalCode

Local-first LLM agent framework written in Rust. Connects to a local Ollama instance, gives the model tools to inspect and edit files, run shell commands, and describe images via a vision sub-agent.

## Features

- **Tool-calling loop** — model decides which tool to call, framework executes it and feeds the result back
- **Streaming responses** — token-by-token output from Ollama
- **Context management** — structured message history with `Message` vector
- **Error handling** — tools return `Result<String, String>`, errors are passed back to the model
- **Sub-agent delegation** — `read_image` spawns a separate vision model to describe an image, keeping the main agent text-only
- **10 built-in tools**:
  - `get_time` — current system time
  - `get_system_info` — OS and architecture
  - `get_user_info` — username / project path
  - `get_your_self_info` — framework self-description
  - `list_paths` — list files and directories
  - `read_file` — read file contents
  - `read_image` — describe an image via a vision model
  - `run_command` — execute shell commands
  - `edit_file` — replace unique `old_text` with `new_text`, create file if missing
  - `mod.rs` — tool registry trait

## Requirements

- Rust (edition 2024)
- [Ollama](https://ollama.com/) running locally
- A tool-capable model (e.g. Qwen 9B) and optionally a vision model

## Usage

```bash
cargo run
