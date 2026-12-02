# Glossary (`obsidian-prism` Rust Port)

- **Obsidian Prism (`obsidian-prism`):** Antigravity UI suite (`v1.0.8`) injected via Chromium DevTools Protocol (CDP).
- **Contract / `HOST_SELECTOR_CONTRACTS`:** 13 tiered DOM anchor specs (`critical`, `major`, `optional`) with `primary` -> `fallback` -> `structural` CSS selectors (`src/compat/host-selectors.cjs`).
- **`CONFIG_SCHEMA` / `DEFAULT_CONFIG`:** Declarative 56-key config schema & 54-key defaults stored in plugin `config.json`.
- **On-Demand Channels (`Ch1..Ch17`):** Independently toggled UI/daemon modules (0 B injected when off), including `periodicModelPicker` (`Ch8`), `thoughtTranslate` (`Ch5`), `wallpaper` (`Ch7`), `omniModule` (`Ch2`/`Ch6`), `projectPartitions` (`Ch17`).
- **CDP Binding (`__agPrism*Call`):** Trusted main-frame `Runtime.addBinding` bridge names validated by the daemon before dispatching host actions.
- **Sidecar Binding:** Loopback `127.0.0.1` HTTP server endpoint with ephemeral port & per-session auth token injected into Antigravity.
