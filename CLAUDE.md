# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

@AGENTS.md

## Commands

### Rust checks (run before opening a PR)

```bash
# Fast compile check without running tests
SQLX_OFFLINE=true cargo check -p <crate>

# Run tests for a specific crate
cargo test -p <crate>

# Native egui app tests
cargo test -p artcraft_native

# Lint (project-wide Cranky config in Cranky.toml)
cargo cranky
```

### Dev servers

**Mac/Linux** — starts Vite and Tauri together:
```bash
./script/artcraft/unix_dev.sh
# or at a specific port:
ARTCRAFT_DEV_PORT=6200 ./script/artcraft/unix_dev.sh
```

**Windows** — two separate terminals:
```powershell
.\script\artcraft\windows_frontend_dev.ps1
.\script\artcraft\windows_rust_dev.ps1
```

**Launcher unit tests** (no Rust compile needed):
```bash
node --test frontend/scripts/unix-dev.test.mjs
```

### Frontend (Nx)

```bash
# From frontend/
npx nx run artcraft:<target>   # build, test, lint, etc.
```

## Architecture

ArtCraft ships as **two independent desktop apps** that share the same API client layer:

| App | Location | Stack | Purpose |
| --- | --------- | ----- | ------- |
| Tauri app | `crates/desktop/artcraft` + `frontend/` | Rust + React/Vite | Shipped product |
| Native app | `artcraft-native/` | Rust + egui | No JS/webview; one exception: Midjourney sign-in |

Backend services and the web API live in the separate `artcraft-services` repository.

### Shared crate layers (bottom → top)

```
crates/schema/public/{enums,tokens}      — database-backed enums and ID tokens
crates/schema/database/sqlite_tasks      — local SQLite task queue
crates/lib/…                             — utility crates (cookie store, JWT, files, …)
crates/api_clients/artcraft/             — artcraft_api_defs (shared types), artcraft_client
                                           (typed endpoint functions), artcraft_router
crates/api_clients/{grok,midjourney,     — per-provider HTTP clients
  openai_sora,worldlabs,fal,kinovi,…}
crates/desktop/artcraft                  — Tauri commands, state, and windows
artcraft-native/src/backend/            — same API surface wired to egui instead of Tauri
```

### Native app data flow

`ArtcraftApp` (egui `App`) owns a `Backend`, which runs all network calls on a Tokio runtime and reports results as `Event`s drained once per frame.  Pages (`CreateImagePage`, `CreateVideoPage`, `CreateAudioPage`) receive an `Env` struct assembled by the `env!` macro, keeping them free of direct state borrows.  The `FeedStore` holds the prompt/media list; `MediaCache` manages image downloads.

Provider support (Midjourney direct, fal API key) is isolated in `artcraft-native/src/backend/providers/`; every provider job is uploaded back into the user's ArtCraft library on completion.

### Tauri app data flow

Each Tauri command lives in its own module under `crates/desktop/artcraft/src/services/<provider>/commands/`.  Shared state is in `state/`; threads (long-lived background tasks) are in `threads/`.  The frontend talks to Rust through typed Tauri IPC, never HTTP.  `artcraft_api_defs` types are shared between the Rust backend and the React frontend via code generation in `artcraft_router`.

### SQLite and SQLx

The local task database lives in `_database/sql/artcraft_migrations/`; offline query metadata is in `.sqlx/`.  Always use `SQLX_OFFLINE=true` for `cargo check`/`cargo test` on the `artcraft` Tauri crate unless you have a live database.

### Frontend (React / Nx)

Nx monorepo under `frontend/`.  Shared libs are in `frontend/libs/`; the app is `frontend/apps/artcraft/`.  State is Zustand.  3D work uses Three.js.  Tauri bindings are in `frontend/libs/tauri-api/` and `frontend/libs/tauri-events/`.
