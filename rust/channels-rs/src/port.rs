//! The Rust port of `src/channels/`.

#![forbid(unsafe_code)]

use serde_json::Value;

const DEFAULT_PROBE_LINES: &[&str] = &[
    "hasOmniBridge: Boolean(window.__agPrismOmniBridge && typeof window.__agPrismOmniBridge.call === 'function'),\n    hasOmniServerMeta: Boolean(window.__agPrismOmniServerMeta && window.__agPrismOmniServerMeta.baseUrl && window.__agPrismOmniServerMeta.token),\n    hasOmni: Boolean(window.__agPrismOmni),\n    omniMode",
    "hasSidebarBridge: Boolean(window.__agPrismSidebarBridge && typeof window.__agPrismSidebarBridge.call === 'function'),\n    hasSidebar: Boolean(window.__agPrismSidebar),\n    sidebarMode",
    "hasHostI18n: Boolean(window.__agPrismHostI18n),\n    hostI18nMode: String(window.__agPrismHostI18n?.getStatus?.()?.mode || ''),\n    hostI18nCodeHash: String(window.__agPrismHostI18n?.__prismCodeHash || '')",
    "hasThought: Boolean(window.__agPrismThought),\n    hasThoughtSettingsUi: Boolean(window.__agPrismThoughtSettingsUi)",
    "hasInlineDiff: Boolean(window.__agPrismInlineDiff && !window.__agPrismInlineDiff.getDebugState?.()?.destroyed)",
    "hasWallpaper: Boolean(window.__agPrismWallpaper && !window.__agPrismWallpaper.getDebugState?.()?.destroyed),\n    hasWallpaperUi: Boolean(typeof window.__prismMountWallpaperUi === 'function'),\n    wallpaperCodeHash: String((window.__agPrismWallpaper || globalThis.__agPrismWallpaper)?.__prismCodeHash || '')",
    "hasPeriodicPicker: Boolean((window.__agPrismPeriodicPicker && window.__agPrismPeriodicPicker.getStatus?.()?.status !== 'destroyed' && window.__agPrismPeriodicPicker.getStatus?.()?.status !== 'off') || (window.__agPrismPeriodicStub && window.__agPrismPeriodicStub.getStatus?.()?.status !== 'destroyed' && window.__agPrismPeriodicStub.getStatus?.()?.status !== 'off')),\n    periodicPickerCodeHash: String((window.__agPeriodicFullLoaded && window.__agPeriodicStubHash) || window.__agPrismPeriodicPicker?.__prismCodeHash || window.__agPrismPeriodicStub?.__prismCodeHash || '')",
    "hasSettingsPanel: Boolean((window.__agPrismSettingsPanel || globalThis.__agPrismSettingsPanel) && window.__agCsLocales && window.__agCsLocales.__isFullLocales),\n    hasSettingsDialog: Boolean(document.querySelector('[role=\"dialog\"]') || document.getElementById('ag-cs-settings-sec')),\n    settingsCodeHash: String((window.__agPrismSettingsPanel || globalThis.__agPrismSettingsPanel)?.__prismCodeHash || ''),\n    needsSettingsChannel: Boolean((document.querySelector('[role=\"dialog\"]') || document.getElementById('ag-cs-settings-sec')) && (!window.__agPrismSettingsPanel || !(window.__agCsLocales && window.__agCsLocales.__isFullLocales)))",
    "hasMascot: Boolean(window.__agDualMascotRig || globalThis.__agDualMascotRig),\n    mascotCodeHash: String((window.__agDualMascotRig || globalThis.__agDualMascotRig)?.__prismCodeHash || '')",
    "hasSuggester: Boolean(window.__agPrismSuggester && !window.__agPrismSuggester.getDebugState?.()?.destroyed),\n    hasSuggesterUi: Boolean(typeof window.__prismMountSuggesterUi === 'function')",
    "hasHomeStudio: Boolean(window.__agPrismHomeStudioPanel || globalThis.__agPrismHomeStudioPanel || window.__agHomeStudioPanel || globalThis.__agHomeStudioPanel),\n    homeStudioCodeHash: String((window.__agPrismHomeStudioPanel || globalThis.__agPrismHomeStudioPanel || window.__agHomeStudioPanel || globalThis.__agHomeStudioPanel)?.__prismCodeHash || ''),\n    needsHomeStudioChannel: Boolean(st?.cfg?.homeLayout === 'studio' && document.querySelector('.agy-home') && !(window.__agPrismHomeStudioPanel || globalThis.__agPrismHomeStudioPanel || window.__agHomeStudioPanel || globalThis.__agHomeStudioPanel))",
    "hasTelemetry: Boolean((window.__agPrismTelemetry || globalThis.__agPrismTelemetry) && (window.__agVialCore || globalThis.__agVialCore) && (window.__agCsPulseVialBridge || globalThis.__agCsPulseVialBridge)),\n    telemetryCodeHash: String((window.__agPrismTelemetry || globalThis.__agPrismTelemetry)?.__prismCodeHash || '')",
    "hasEffortSlider: Boolean(window.__agPrismEffortSlider || globalThis.__agPrismEffortSlider),\n    effortSliderCodeHash: String((window.__agPrismEffortSlider || globalThis.__agPrismEffortSlider)?.__prismCodeHash || '')",
    "hasWorkbenchEnhancer: Boolean(window.__agPrismHostEnhancer || globalThis.__agPrismHostEnhancer),\n    workbenchEnhancerCodeHash: String((window.__agPrismHostEnhancer || globalThis.__agPrismHostEnhancer)?.__prismCodeHash || '')",
    "hasContextMenu: Boolean((window.__agPrismContextMenu || globalThis.__agPrismContextMenu) && !(window.__agPrismContextMenu || globalThis.__agPrismContextMenu).getState?.()?.destroyed),\n    contextMenuCodeHash: String((window.__agPrismContextMenu || globalThis.__agPrismContextMenu)?.__prismCodeHash || '')",
    "hasProjectPartitions: Boolean((window.__agPrismProjectPartitions || globalThis.__agPrismProjectPartitions) && (window.__agPrismProjectPartitions || globalThis.__agPrismProjectPartitions).getStatus?.()?.status !== 'destroyed'),\n    projectPartitionsCodeHash: String((window.__agPrismProjectPartitions || globalThis.__agPrismProjectPartitions)?.__prismCodeHash || '')",
];

fn as_plain_string(val: &Value) -> Option<String> {
    if let Value::String(s) = val {
        return Some(s.clone());
    }
    if let Some(units) = crate::js::string_units(val) {
        return Some(String::from_utf16_lossy(&units));
    }
    None
}

fn contains_set_pref_ci(src: &str) -> bool {
    let bytes = src.as_bytes();
    let needle = b"setprefvalue";
    if bytes.len() < needle.len() {
        return false;
    }
    for i in 0..=bytes.len() - needle.len() {
        if bytes[i..i + needle.len()].eq_ignore_ascii_case(needle) {
            return true;
        }
    }
    false
}

/// Port of `isSafeV2SidebarClientSource` (`src/channels/builders-core.cjs:44`).
pub fn is_safe_v2_sidebar_client_source(src: Value) -> Result<Value, String> {
    let Some(text) = as_plain_string(&src) else {
        return Ok(Value::Bool(false));
    };
    if text.trim().is_empty() {
        return Ok(Value::Bool(false));
    }
    if !text.contains("SIDEBAR_STUDIO_CLIENT_V2") {
        return Ok(Value::Bool(false));
    }
    if contains_set_pref_ci(&text) {
        return Ok(Value::Bool(false));
    }
    Ok(Value::Bool(true))
}

/// Port of `resolvePeriodicPickerMode` (`src/channels/registry.cjs:35`).
pub fn resolve_periodic_picker_mode(cfg: Value) -> Result<Value, String> {
    let raw = cfg.as_object().and_then(|o| o.get("periodicModelPicker"));
    if let Some(v) = raw {
        if *v == Value::Bool(false) || *v == Value::String("off".to_string()) {
            return Ok(Value::String("off".to_string()));
        }
        if let Some(s) = as_plain_string(v) {
            let low = s.trim().to_ascii_lowercase();
            if low == "off" || low == "false" {
                return Ok(Value::String("off".to_string()));
            }
            if low == "keyboard3d" || low == "3d" {
                return Ok(Value::String("keyboard3d".to_string()));
            }
        }
    }
    Ok(Value::String("standard".to_string()))
}

/// Port of `buildPageHealthProbeExpression` (`src/channels/registry.cjs:463`).
pub fn build_page_health_probe_expression(specs: Value) -> Result<Value, String> {
    let snippets: Vec<String> = if crate::js::is_undefined(&specs) {
        DEFAULT_PROBE_LINES
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    } else if let Some(arr) = specs.as_array() {
        arr.iter()
            .filter_map(|item| {
                item.as_object()
                    .and_then(|o| o.get("probeExpr"))
                    .and_then(as_plain_string)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            })
            .collect()
    } else if specs.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'map')".into());
    } else {
        return Err("TypeError: specs.map is not a function".into());
    };

    let channel_probe_snippets = snippets.join(",\n    ");
    let expr = format!(
        r#"(() => {{
  const root = typeof document !== 'undefined' && document.documentElement;
  if (!root || document.readyState === 'loading') return {{ ready: false }};
  const api = window.__agPrism;
  const isHostDom = Boolean(
    api ||
      (document.body &&
        document.body.classList &&
        (document.body.classList.contains('theme-standalone') || document.body.classList.contains('monaco-workbench'))) ||
      document.querySelector(
        '.agy-shell, .agy-home, [data-testid="aux-pane-split"], [data-testid="conversation-view"], [data-testid="agent-input-box"], [data-testid="model-selector-trigger"], .monaco-workbench'
      )
  );
  const st = api && typeof api.getState === 'function' ? api.getState() : null;
  const telMode = st?.cfg?.telemetryModule || 'auto';
  const omniMode = st?.cfg?.omniModule || 'on';
  const sidebarMode = st?.cfg?.sidebarStudio === 'on' ? 'on' : 'off';
  const needTelCheck = Boolean(api && telMode !== 'off');
  const hasPulseBar = needTelCheck && Boolean(
    (typeof document.getElementById === 'function' &&
      (document.getElementById('ag-prism-pulse-bar') || document.getElementById('ag-pulse-status-bar'))) ||
      document.querySelector('[data-ag-prism-pulse-bar="true"], [data-ag-pulse-bar="true"]')
  );
  const isHome = needTelCheck && !hasPulseBar && Boolean(document.querySelector('.agy-home, [data-testid="home-greeting"]'));
  const hasModelBtn = needTelCheck && !hasPulseBar && !isHome && Boolean(document.querySelector('[data-testid="model-selector-trigger"]'));
  return {{
    ready: true,
    isHostDom,
    href: (typeof location !== 'undefined' && location && typeof location.href === 'string') ? location.href : '',
    title: typeof document.title === 'string' ? document.title.slice(0, 200) : '',
    scopeAttr: root.getAttribute('data-ag-prism-scope') || '',
    prismAttr: root.getAttribute('data-ag-prism') || '',
    hasPrism: Boolean(api),
    hasRepoBridge: Boolean(window.__agPrismRepoBridge),
    hasThoughtBridge: Boolean(window.__agPrismThoughtBridge && typeof window.__agPrismThoughtBridge.cacheStats === 'function'),
    hasUsageBridge: Boolean(window.__agPrismUsageBridge && typeof window.__agPrismUsageBridge.listSummaries === 'function'),
    {channel_probe_snippets},
    codeHash: (api && api.codeHash) || '',
    hasLegacyCss: Boolean(document.getElementById('ag-claude-style-css')),
    needsDashboardSync: Boolean(api && telMode !== 'off' && !isHome && hasModelBtn && !hasPulseBar),
  }};
}})()"#
    );
    Ok(Value::String(expr))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn guards_sidebar_source_and_resolves_picker() {
        assert_eq!(
            is_safe_v2_sidebar_client_source(json!("const MARK='SIDEBAR_STUDIO_CLIENT_V2';"))
                .unwrap(),
            json!(true)
        );
        assert_eq!(
            is_safe_v2_sidebar_client_source(json!(
                "const MARK='SIDEBAR_STUDIO_CLIENT_V2'; setPrefValue();"
            ))
            .unwrap(),
            json!(false)
        );
        assert_eq!(
            resolve_periodic_picker_mode(json!({ "periodicModelPicker": "3D" })).unwrap(),
            json!("keyboard3d")
        );
    }

    #[test]
    fn builds_health_probe_with_default_specs() {
        let out = build_page_health_probe_expression(crate::js::undefined()).unwrap();
        let text = out.as_str().unwrap();
        assert!(text.contains("hasOmniBridge"));
        assert!(text.contains("hasProjectPartitions"));
    }
}
