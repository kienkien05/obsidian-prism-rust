# Architecture Decisions (`obsidian-prism` -> Pure Rust Port)

Source reference: `RMvdesi/obsidian-prism` (`v1.0.8`, commit `c9a3c0f3c5100a48d29663c5f6186a21b23100be`).

## ADR-001: Hybrid Native Rust Host + Chromium DOM/CSS Injection Boundary
- Status: accepted (2026-12-01)
- Context: Google Antigravity runs Electron/Chromium (`Antigravity v2.36.0`). Native x86_64 binaries cannot run directly inside the renderer DOM/WebGL2 context, while the Node.js daemon, installer, CDP transport, payload compiler, and local HTTP sidecar services (`212` source files, `166,300` LOC, zero external npm packages) run on the OS host.
- Decision: Port all host-side runtime components (CLI, installer/uninstaller, persistent background daemon, CDP WebSocket client, shortcut `.lnk` patcher, payload compiler/bundler, HTTP/range-streaming sidecars for Wallpaper, Omni Viewer, Thought Translator, Sidebar Studio, Usage Telemetry, Project Partitions, Conversation Archiver) to pure Rust (`tokio` + `axum` + `tokio-tungstenite`). CSS/DOM/WebGL2 UI injected into Chromium is compiled, compressed, and served/injected by the Rust daemon (with optional future `wasm32` compilation for heavy browser-side compute).
- Consequences: Eliminates Node.js dependency at runtime while preserving all 17 Obsidian Prism channels and visual appearance inside Antigravity.

## ADR-002: Full Multi-Wave Scope & Schema Compatibility
- Status: accepted (2026-12-01)
- Context: `obsidian-prism` defines 54 units across 17 feature channels and stores user configuration in `~/.gemini/config/plugins/obsidian-prism/config.json` (56 `CONFIG_SCHEMA` keys, 54 `DEFAULT_CONFIG` keys).
- Decision: Port all features across staged Waves:
  - Wave 1: `src/compat/`, `src/config/`, `src/security/`, `src/cdp/` + `rust/app` CLI front-door.
  - Wave 2: `src/compiler/`, `src/channels/`, `src/daemon/`, `src/platform/`, `inject.js`, `remove.js`, `tools/`.
  - Wave 3: Sidecar services (`wallpaper-service`, `omni-server`, `translator-service`, `sidebar-service`, `suggester-service`, `conversation-archive`).
  - Wave 4: Renderer/UI bundling & optional WASM offload.
  Preserve exact JSON config schemas, HTTP routes, and CDP bindings so existing plugin data migrates seamlessly.
- Consequences: Both Node and Rust can run against compatible config layouts during progressive cutover.

## ADR-003: In-Repo `rust/` Workspace & Parallel Cutover
- Status: accepted (2026-12-01)
- Context: `obsidian-prism` ships 135 Node test files (`test/*.test.mjs`, `test/gates/*.test.mjs`) that form an authoritative behavioral oracle.
- Decision: Keep the Rust workspace inside `<repo-root>/rust/` per `rust-anything` convention. Keep the live Node plugin running until Wave 1–2 pass unit gates and whole-app replay before switching `~/.gemini/config/plugins/obsidian-prism` to the Rust binary.
- Consequences: Zero disruption to active Antigravity UI while porting and differential-testing each unit.

## ADR-004: Windows x86_64 Primary Target & Per-Wave Checkpoints
- Status: accepted (2026-12-01)
- Context: Target machine runs Windows 11 `x86_64-pc-windows-msvc` with `rustc 1.100.0` / `cargo 1.100.0`.
- Decision: Target `x86_64-pc-windows-msvc` first, maintain exact JSON/HTTP/exit-code parity with the original, and stop after each Wave to report verified test/gate results before starting the next Wave.
- Consequences: Fast native Windows iteration (Scheduled Tasks / detached `windows_subsystem = "windows"` / `.lnk` patching) without cross-OS packaging blockers in Wave 1–3.

## ADR-005: P0/P1 Upstream Fixes & Feature Prioritization
- Status: accepted (2026-12-01)
- Context: Upstream `RMvdesi/obsidian-prism` issues & post-`v1.0.8` PRs identify critical data-loss, UI-freeze, telemetry-leak, and Windows integration bugs alongside `v1.0.9+` features.
- Decision: Pull critical fixes and essential features forward into Wave 1–3 before nice-to-have polish:
  - P0 (Wave 1–2): UTF-8 BOM stripping on `config.json` (`PR #211`), Omni large-`.html` freeze guard (`Issue #220`), per-window quota/telemetry isolation (`PR #217`/`#199`), Windows `titleBarOverlay` sync (`PR #218`/`#129`), locale-agnostic Settings mount (`Issue #207`), clean native Rust binary avoiding AV heuristics (`Issue #190`).
  - P1 (Wave 2–3): `AutoScroll` bottom black-gap fix (`PR #215`), Orchestrator effort bar sync (`PR #231`), `xterm.js` `options.fontFamily` (`PR #209`/`#200`), `projectPartitions` row actions (`PR #223`), `PR #226/#227/#222`, `custom.css` hot-reload (`PR #185`), `prismDock` (`Ch20`), `sidePanelVtabs` (`PR #104`), `contextGuard` (`PR #141`), multimodal 512K estimate (`Issue #221`).
  - P2 (Wave 4 / deferred): Prompt Enhancer (`PR #118`), Chat Mode Claude picker (`Issue #212`), focus-idle `conv-aura` (`Issue #213`), mascot bond levels (`PR #204`), Marketplace back button (`Issue #225`), optional 3D periodic keyboard DLC.
- Consequences: Core stability, data integrity, and Windows polish land first without delaying Wave 1–2 cutover.
