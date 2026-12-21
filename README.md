# Strawberry

Strawberry is a local-first desktop memory and workspace organizer for students
and developers. The project aims to reduce the time spent rebuilding
context after switching tasks or returning to a project the next day.

It combines a searchable record of chats and notes, workspace snapshots, a
clipboard inbox, screen memory and a personal planner in a desktop application.
Core features use deterministic processing and do not require an LLM.

**Stack:** Rust, Tauri v2, React, TypeScript, SQLite and FTS5.

## Features

| Area | Purpose |
| --- | --- |
| Workspace snapshots | Record open applications and working context for later restoration. |
| Context recall | Retrieve recent work and related notes without reconstructing a session from scratch. |
| Screen memory | Index captured frames so previous visual context is easier to find. |
| Knowledge tree | Organize conversations, notes and imported artifacts; extract structured briefs in Rust. |
| Clipboard inbox | Review copied text and images before saving them to the local database. |
| Planner | Track habits, focus sessions and schedules alongside project context. |
| Optional intelligence | Use a configured local Ollama model or an external OpenAI-compatible provider. |

## Architecture

```text
React / TypeScript interface
        |
     Tauri IPC
        |
Rust application services ---- SQLite / FTS5 + local files
        |
Shared strawberry-core library

Clipboard daemon ------------- local capture store
        |
Optional local Ollama embeddings
```

- `src/`: user interface, navigation and client-side state.
- `src-tauri/`: desktop application, IPC commands, persistence, workspace and memory services.
- `strawberry-core/`: reusable extraction, handoff, search and privacy logic.
- `capture-daemon/`: clipboard monitoring, capture notifications and local indexing.

## Privacy and limitations

Strawberry is local-first, not strictly offline in every configuration.
Deterministic core features work without cloud AI. Optional Ollama integration
uses a local service, while a configured BYOK (bring-your-own-key) provider
can send prompts to its external API. Configured providers may also receive
connection checks. Review provider settings before processing private data.

The clipboard daemon requires an explicit save action for notification-based
captures. If notifications are unavailable, the capture is discarded. Text
privacy rules block or redact recognized sensitive patterns before storage.
For images, a detected privacy violation rejects both the derived text and
the original image.

The current image layout extractor approximates visual structure; it is not
reliable character-recognition OCR. It cannot guarantee that secrets in an
image have been detected. Images approved for storage are saved as original
pixels, not sanitized copies. Review them before selecting Save.

Application data is stored locally in SQLite and files. Provider credentials
use the operating system's credential store where supported; local memory
and image files should not be treated as an encrypted vault. Review captured
data and retention settings before using Strawberry with sensitive material.

## Getting started

The primary development target is Arch Linux with KDE Plasma and Wayland.
Windows and macOS are potential desktop targets, but platform-specific
capture and workspace restoration require separate verification.

Install Node.js, a stable Rust toolchain, the Tauri platform dependencies
(including WebKitGTK on Linux), and any optional desktop integration tools.

From the repository root:

```bash
npm ci
npm run tauri dev
```

To build a desktop bundle on the current platform:

```bash
npm run tauri build
```

The clipboard daemon is a separate process:

```bash
cargo run --manifest-path capture-daemon/Cargo.toml --release
```

## Development checks

```bash
npm run check:ts
cargo test --manifest-path strawberry-core/Cargo.toml
cargo test --manifest-path capture-daemon/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
```

Run tests against an isolated test profile, not your everyday application data.
Some existing integration tests open the application database or depend on
local desktop services and Ollama. Platform-specific workflows must be checked
on a real desktop before claiming release support.

## Project status

Originally developed for the Razorpay buildathon. Strawberry is an active
desktop application prototype. Current priorities include privacy hardening,
repeatable builds, regression testing and reliable workspace restoration.

Maintained by [@shivanshchatgpt-dotcom](https://github.com/shivanshchatgpt-dotcom).
