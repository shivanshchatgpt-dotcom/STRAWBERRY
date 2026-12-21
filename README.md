# Strawberry

Strawberry is a local-first desktop application for managing work context,
personal knowledge, and daily tasks. It helps students and developers return
to a project without rebuilding their previous workspace or searching through
scattered notes and conversations.

**Rust · Tauri v2 · React · TypeScript · SQLite**

## Features

| Feature | Purpose |
| --- | --- |
| Workspace snapshots | Record applications, browser context, and working directories for later review or restoration. |
| Context recall | Reconstruct recent work and find related notes. |
| Knowledge tree | Organize and search saved conversations, notes, code, and extracted artifacts. |
| Clipboard inbox | Classify copied text and images, then index captures in the local database. |
| Screen memory | Capture and index visual context with configurable filtering. |
| Planner | Manage habits, focus sessions, tasks, and calendar events. |
| Optional intelligence | Configure local Ollama or an external OpenAI-compatible provider. |

## Architecture

```mermaid
flowchart LR
    UI[React and TypeScript] -->|Tauri IPC| App[Rust application services]
    App --> Core[Shared Strawberry core]
    App --> DB[(SQLite and FTS5)]
    Daemon[Clipboard capture daemon] --> Core
    Daemon --> DB
```

- `src/` — desktop interface, views, and client-side state.
- `src-tauri/` — Tauri commands, memory services, workspace restoration, and local persistence.
- `strawberry-core/` — shared deterministic extraction, search, handoff, and privacy logic.
- `capture-daemon/` — clipboard monitoring, capture notifications, and local indexing.

The deterministic core is independent of language models. Optional AI providers
are integrated separately so the application can operate without them.

## Run locally

The primary development platform is Arch Linux with KDE Plasma and Wayland.
Other desktop platforms require separate verification of their native integrations.

Install Node.js, a stable Rust toolchain, and the Tauri platform build
dependencies (including WebKitGTK on Linux).

```bash
git clone https://github.com/shivanshchatgpt-dotcom/STRAWBERRY.git
cd STRAWBERRY

npm ci
npm run tauri dev
```

Build a desktop bundle for the current platform:

```bash
npm run tauri build
```

Run the optional clipboard capture daemon:

```bash
cargo run --manifest-path capture-daemon/Cargo.toml --release
```

Review the clipboard capture settings and privacy limitations before starting
the daemon with sensitive material on your clipboard.

## Development checks

```bash
npm run check:ts
cargo test --manifest-path strawberry-core/Cargo.toml
cargo test --manifest-path capture-daemon/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
```

Use an isolated test profile. Some integration tests depend on native desktop
services, local application data, or a running Ollama instance.

Use professional English for application-owned UI text, documentation, and
new code comments. Preserve multilingual user content and language-recognition
test cases.

## Privacy and current scope

Strawberry stores application data locally in SQLite and files. Core
functionality does not require cloud AI; optional external providers can
receive prompts when configured and used. Provider credentials are handled
through the application's credential storage where supported.

Text capture includes rule-based screening for recognized secret patterns.
The clipboard image layout extractor is not reliable character-recognition OCR,
and the current capture flow can persist original image pixels. The current
notification fallback may also save a capture when desktop notifications are
unavailable. Do not treat those mechanisms as complete secret detection or
an encrypted vault.

Workspace restoration and capture support depend on the operating system and
available native tools. Cross-platform builds, capture privacy, and repeatable
release testing remain active development priorities.

## Project background

Strawberry was originally developed for the Razorpay buildathon. The project
continues as a local-first desktop application prototype, with a focus on
reliable context restoration and practical memory tools.

For implementation details, see the [autonomy architecture](docs/AUTONOMY.md)
and [engineering roadmap](docs/architecture/STRAWBERRY-PLATFORM-ROADMAP.md).

---

Maintained by [@shivanshchatgpt-dotcom](https://github.com/shivanshchatgpt-dotcom).
