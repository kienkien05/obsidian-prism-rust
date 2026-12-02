# Port Map (`obsidian-prism` -> Rust)

- **Goal:** Port `RMvdesi/obsidian-prism` (`v1.0.8`) host runtime, CLI, daemon, compiler, CDP engine, and all 17 sidecar services to standalone Rust (`x86_64-pc-windows-msvc`), keeping Chromium DOM/CSS/WebGL2 injection compatible.
- **ADRs:** [DECISIONS.md](DECISIONS.md) | **Terms:** [GLOSSARY.md](GLOSSARY.md)

## Wave 1 — Foundation & Front-Door
| Unit | Crate | Status | Notes |
|---|---|---|---|
| `src/compat/` | `rust/compat-rs` | done | `buildLiveProbeExpression` (`113/113` recorded cases, `cargo test` 2/2) |
| `src/config/` | `rust/config-rs` | done | 56-key schema, validators, alias reconciliation, UTF-8 BOM guard (`138/138` recorded cases, `cargo test` 1/1) |
| `src/security/` | `rust/security-rs` | done | SSRF IPv4/IPv6 guard, watcher lookup, base64 path decode (`514/514` recorded cases, `cargo test` 1/1) |
| `src/cdp/` | `rust/cdp-rs` | done | Target eligibility, sensitive URL redaction, swarm URL check (`36/36` recorded cases, `cargo test` 3/3) |
| CLI Front Door | `rust/app` | done (Wave 1 scaffold) | `clap` binary (`probe-host-compat`), `5/5` recorded cases pass (`100%` Node fallback until Wave 2 wiring) |

## Wave 2 — Daemon, Compiler, Utils, Platform & P0 Fixes
| Unit | Crate / Target | Status | Notes |
|---|---|---|---|
| `src/utils/` | `rust/utils-rs` | done (13 pure exports) | Hash/eval-JSON, 9-locale summary & service-locale, sync-manifest validators (`923/923` cases, `cargo test` 2/2, `17/17` Node tests) |
| `src/compiler/` | `rust/compiler-rs` | partial (16 pure exports done) | `minifyGlsl`, all 11 pure `cache-validate.cjs` checks, tokenizer/surrogate/lang helpers (`1015/1015` cases, `cargo test` 2/2); heavy AST packers/factories kept for later wave |
| `src/channels/` | `rust/channels-rs` | partial (3 pure exports done) | `isSafeV2SidebarClientSource`, `resolvePeriodicPickerMode`, `buildPageHealthProbeExpression` (`35/35` cases, `cargo test` 2/2); builders/teardown strings kept for Wave 4 |
| `src/platform/` | `rust/platform-rs` | partial (16 pure exports done) | Shortcut CDP flags, `parseWindowsTasklistCsv`, `matchesExpectedDaemonSignature`, `isElectronHostBinaryPath`, `parseRegQueryValue`, manifest classifier (`939/939` cases, `cargo test` 2/2); FS/spawn/LNK buffer I/O kept until native `rust/app` lift |
| `src/daemon/` & P0 fixes | `src/daemon/`, `settings-panel.js`, `style.css`, `ui-runtime.js` | P0 fixes done; native daemon open | Landed P0 `#217` (per-window/scope `QuotaForceRefreshGuard`), P0 `#218` (Windows `titleBarOverlay` tokens + `colorScheme` sync), P0 `#207` (locale-agnostic Settings mount); pure-Rust `tokio`/`tungstenite` daemon + CLI lift in Wave 3/4 |

## Wave 3 — Sidecar HTTP & Service Modules
| Unit | Status | Notes |
|---|---|---|
| `vendor/wallpaper/` (`wallpaper-service.mjs`) | open | Local `127.0.0.1` range-streaming media server |
| `vendor/omni-viewer/` (`omni-server.mjs`) | open | Built-in file streaming & workbench service |
| `vendor/thought-translator/` (`translator-service.mjs`) | open | Machine / AI streaming CoT translator & proxy client |
| `vendor/sidebar-studio/`, `vendor/prompt-suggester/`, `sidecars/daemon/conversation-archive.mjs` | open | Chat workspace state, prompt suggestions, offline archiver |

## Wave 4 — UI Asset Pipeline & Optional WASM Offload
| Unit | Status | Notes |
|---|---|---|
| In-browser JS/CSS UI (`style.css`, `ui-runtime.js`, `settings-panel.js`, 17 vendor UIs) | open | Embedded & served cleanly by Rust daemon (`wasm32` offload optional) |
