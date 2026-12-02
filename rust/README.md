# Obsidian Prism — Rust N-API Core & Performance Fork (`rust-port`)

Experimental Rust N-API port (Wave 1–2) + runtime FPS / conversation-switch optimizations built on top of [`RMvdesi/obsidian-prism`](https://github.com/RMvdesi/obsidian-prism) `v1.0.8` (`c9a3c0f3`).

> **Note:** Compiled native `.node` binaries and `target/` artifacts are gitignored. Every JS shim in `src/` automatically falls back to pure JS when native `.node` addons are not built locally, so existing Node tests continue to run with zero npm runtime dependencies.

## What's Included

### 1. Rust N-API Core Crates (`#![forbid(unsafe_code)]`) — Wave 1 & Wave 2
8 safe Rust N-API crates with differential parity against the original Node oracle (**3,713 / 3,713** recorded cases matching) + `rust/app` CLI (`5/5` replay cases):

| Crate | Source Unit | Differential Cases |
|---|---|---:|
| `rust/compat-rs` | `src/compat/` | 113 / 113 |
| `rust/config-rs` | `src/config/` | 138 / 138 |
| `rust/security-rs` | `src/security/` | 514 / 514 |
| `rust/cdp-rs` | `src/cdp/` | 36 / 36 |
| `rust/utils-rs` | `src/utils/` | 923 / 923 |
| `rust/channels-rs` | `src/channels/` | 35 / 35 |
| `rust/compiler-rs` | `src/compiler/` | 1,015 / 1,015 |
| `rust/platform-rs` | `src/platform/` | 939 / 939 |
| `rust/app` | `probe-host-compat` CLI | 5 / 5 replay |

See [DECISIONS.md](./DECISIONS.md), [MAP.md](./MAP.md), and [GLOSSARY.md](./GLOSSARY.md) for architecture notes.

### 2. Runtime FPS, GPU Compositing & Conversation-Switch Fixes
Diagnosed on live Antigravity via Chrome DevTools Protocol (`Performance.getMetrics` + `long-animation-frame`):
- **GPU Compositing Fix (`style.css`):** Removed `opacity: 1 !important` on `[data-testid="status-loading-spinner"] [data-agent-state-dot]:first-child` (which overrode `@keyframes ag-st-p` and forced Blink off the GPU compositor onto 144Hz main-thread `RecalcStyle`, burning ~30% main-thread time at idle) and added `will-change: transform` / `will-change: transform, opacity`.
- **Instant Conversation Switching (`stream-choreography.js`, `ui-runtime.js`, `style.css`):** Removed the 150–380ms viewport fade-out exit delay and 1-rAF `opacity: 0` pause on sidebar switch, scoped post-switch hydration (`syncBleedTables`, `syncWf`, `hostEnhancerSync`) to the switched conversation view instead of full-document `{ f: true }`, and isolated conversation `>= 40` node mutation bursts from triggering sidebar/overlay/settings scans.
- **Zero-Spike Rim & Ripple Guards (`prism-rim-canvas.js`, `home-ripple-host.js`):** Stopped child `transitionend`/`animationend` events from forcing full `rfBox()` rescans, throttled scroll & streaming rim repaints (`32ms`), avoided redundant `markDirty` invalidations, and skipped mounting home WebGL2 ripple when `.agy-home` is hidden.
- **Caret Responsiveness & Theme-Colored Particles (`smooth-caret.js`):** Coalesced caret rAF scheduling without canceling pending keystroke frames (`18ms` glide), plus an optional 72-slot pooled canvas particle burst on typing/deletion that auto-hides (`display: none`) at 0 FPS when idle.

## Building Native Rust Addons Locally

Requires Rust (`cargo` / `rustc`) and Node.js `>= 22`:

```bash
# Build any crate (example: utils-rs)
cargo build --release --manifest-path rust/utils-rs/Cargo.toml
# Copy compiled cdylib to rust/utils-rs/utils_rs.node (Windows: .dll -> .node, Linux: .so -> .node, macOS: .dylib -> .node)

# Run Rust tests on a crate
cargo test --manifest-path rust/utils-rs/Cargo.toml

# Run Node verification & architecture/budget/perf gates
npm run test:gates
```

## License

GPL-3.0 — preserves all original upstream licensing, `NOTICE`, and `THIRD_PARTY_NOTICES.md` from `RMvdesi/obsidian-prism`.
