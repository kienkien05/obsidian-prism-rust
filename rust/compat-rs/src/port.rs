//! The Rust port of `src/compat/` (`host-selectors.cjs`).

#![forbid(unsafe_code)]

use serde_json::{Value, json};

/// Embedded snippet defining DOM evaluation helpers inside the injected browser expression.
const PROBE_BODY_TEMPLATE: &str = r#"  const qsa = (sel) => { try { return sel ? Array.from(document.querySelectorAll(sel)) : []; } catch { return []; } };
  const geom = (nodes) => {
    let visibleCount = 0, sampleRect = null;
    for (let i = 0; i < nodes.length; i++) {
      try {
        const r = nodes[i].getBoundingClientRect();
        if (r && r.width > 0 && r.height > 0) {
          visibleCount += 1;
          if (!sampleRect) sampleRect = { x: Math.round(r.x), y: Math.round(r.y), width: Math.round(r.width), height: Math.round(r.height) };
        }
      } catch {}
    }
    return { visibleCount, sampleRect };
  };
  let primary = 0, fallback = 0, structural = 0, missing = 0, deferred = 0, brokenCritical = 0, degradedCore = 0;
  const results = contracts.map((c) => {
    const p = qsa(c.primary), f = p.length ? [] : qsa(c.fallback), s = p.length || f.length ? [] : qsa(c.structural);
    let matchedLayer = 'none', nodes = [], status = 'MISSING', fragile = false, matchedSelector = '';
    if (p.length) { matchedLayer = 'primary'; nodes = p; status = 'OK'; matchedSelector = c.primary; primary += 1; }
    else if (f.length) { matchedLayer = 'fallback'; nodes = f; status = 'FALLBACK_ONLY'; matchedSelector = c.fallback; fallback += 1; if (c.tier === 'critical' || c.tier === 'major') degradedCore += 1; }
    else if (s.length) { matchedLayer = 'structural'; nodes = s; status = 'FALLBACK_ONLY'; fragile = c.structuralFragile; matchedSelector = c.structural; structural += 1; if (c.tier === 'critical' || c.tier === 'major') degradedCore += 1; }
    else if (shellOnly && c.scope !== 'shell') { status = 'DEFERRED_DYNAMIC'; deferred += 1; }
    else { status = c.tier === 'critical' ? 'BROKEN_CRITICAL' : 'MISSING'; missing += 1; if (c.tier === 'critical') brokenCritical += 1; }
    const g = geom(nodes);
    return { id: c.id, tier: c.tier, scope: c.scope, status, matchedLayer, fragile, count: nodes.length, visibleCount: g.visibleCount, sampleRect: g.sampleRect, sinceHostVersion: c.sinceHostVersion, affectedModules: c.affectedModules, matchedSelector };
  });
  const overallStatus = brokenCritical > 0 ? 'BROKEN_CRITICAL' : (degradedCore > 0 ? 'FALLBACK_ONLY' : 'OK');
  return {
    overallStatus, mode: shellOnly ? 'shell-snapshot' : 'live', total: contracts.length,
    counts: { primary, fallback, structural, missing, deferred, brokenCritical },
    host: {
      title: String(document.title || ''), protocol: String(location && location.protocol || ''),
      userAgent: typeof navigator !== 'undefined' ? String(navigator.userAgent || '') : '',
      prismVersion: document.documentElement ? String(document.documentElement.getAttribute('data-ag-prism') || '') : '',
    },
    results,
  };
})()"#;

fn default_host_selector_contracts() -> Vec<Value> {
    vec![
        json!({
            "id": "sidebarSplit", "tier": "critical", "scope": "shell", "sinceHostVersion": "2.33.0",
            "affectedModules": ["style.css", "ui-runtime.js", "host-workbench-enhancer.js"],
            "primary": { "selector": "[data-testid=\"sidebar-split\"]" },
            "fallback": { "selector": "[data-testid=\"conversation-list-sidebar\"], .agy-shell [data-testid=\"sidebar-sash\"]" },
            "structural": { "selector": ".agy-shell aside, .agy-shell nav", "fragile": true }
        }),
        json!({
            "id": "hoverCardPortal", "tier": "optional", "scope": "overlay", "sinceHostVersion": "2.34.0",
            "affectedModules": ["style.css", "ui-runtime.js"],
            "primary": { "selector": "[data-radix-popper-content-wrapper], [data-testid=\"hover-card-content\"]" },
            "fallback": { "selector": ".agy-overlay[role=\"tooltip\"], .agy-popover" },
            "structural": { "selector": "body > div[style*=\"translate\"]", "fragile": true }
        }),
        json!({
            "id": "modelSelectorTrigger", "tier": "critical", "scope": "conversation", "sinceHostVersion": "2.33.0",
            "affectedModules": ["ui-runtime.js", "vendor/periodic-picker/periodic-picker.js", "vendor/effort-slider/slider-coexist.js"],
            "primary": { "selector": "[data-testid=\"model-selector-trigger\"]" },
            "fallback": { "selector": "button[aria-haspopup=\"listbox\"][aria-label*=\"model\" i], .agy-model-trigger" },
            "structural": { "selector": "[data-testid=\"composer-footer\"] button[aria-expanded]", "fragile": true }
        }),
        json!({
            "id": "modelSelectorPanel", "tier": "optional", "scope": "overlay", "sinceHostVersion": "2.33.0",
            "affectedModules": ["style.css", "ui-runtime.js", "vendor/periodic-picker/periodic-picker.js"],
            "primary": { "selector": "[data-testid=\"model-selector-panel\"]" },
            "fallback": { "selector": "[role=\"listbox\"][aria-label*=\"model\" i], .agy-fastpick" },
            "structural": { "selector": "[data-radix-popper-content-wrapper] [role=\"menu\"]", "fragile": true }
        }),
        json!({
            "id": "composerFooter", "tier": "major", "scope": "conversation", "sinceHostVersion": "2.33.0",
            "affectedModules": ["style.css", "ui-runtime.js", "vendor/effort-slider/slider-coexist.js"],
            "primary": { "selector": "[data-testid=\"composer-footer\"], [data-testid=\"agent-input-footer\"]" },
            "fallback": { "selector": ".agy-composer-footer, [data-testid=\"agent-input-box\"] footer" },
            "structural": { "selector": "[data-testid=\"agent-input-box\"] > div:last-child", "fragile": true }
        }),
        json!({
            "id": "composerEditor", "tier": "critical", "scope": "conversation", "sinceHostVersion": "2.33.0",
            "affectedModules": ["style.css", "ui-runtime.js", "smooth-caret.js", "vendor/prompt-suggester/suggester-client.js"],
            "primary": { "selector": "[data-testid=\"agent-input-box\"], [data-testid=\"composer-editor\"]" },
            "fallback": { "selector": ".agy-composer [contenteditable=\"true\"], .ProseMirror[contenteditable=\"true\"]" },
            "structural": { "selector": "div[role=\"textbox\"][contenteditable=\"true\"]", "fragile": true }
        }),
        json!({
            "id": "conversationView", "tier": "critical", "scope": "conversation", "sinceHostVersion": "2.33.0",
            "affectedModules": ["style.css", "ui-runtime.js", "stream-choreography.js", "conv-aura.js", "context-menu-btw.js"],
            "primary": { "selector": "[data-testid=\"conversation-view\"], [data-cascade-id]" },
            "fallback": { "selector": ".agy-conversation, [data-testid=\"chat-panel\"]" },
            "structural": { "selector": "main [data-testid*=\"conversation\"]", "fragile": true }
        }),
        json!({
            "id": "autoscrollViewport", "tier": "major", "scope": "conversation", "sinceHostVersion": "2.34.0",
            "affectedModules": ["style.css", "ui-runtime.js", "host-workbench-enhancer.js"],
            "primary": { "selector": "[data-testid=\"autoscroll-viewport\"], [data-ag-autoscroll=\"true\"]" },
            "fallback": { "selector": ".agy-scroll-viewport, [data-testid=\"conversation-view\"] [data-radix-scroll-area-viewport]" },
            "structural": { "selector": "[data-testid=\"conversation-view\"] .overflow-y-auto", "fragile": true }
        }),
        json!({
            "id": "overviewPanelHost", "tier": "major", "scope": "shell", "sinceHostVersion": "2.34.0",
            "affectedModules": ["style.css", "ui-runtime.js", "vendor/omni-viewer/omni-client.js"],
            "primary": { "selector": "[data-testid=\"overview-panel-host\"], [data-testid=\"overview-panel\"]" },
            "fallback": { "selector": "[data-testid=\"aux-pane-split\"], [data-testid=\"overview-panel-host-sibling\"]" },
            "structural": { "selector": ".agy-shell aside:last-of-type", "fragile": true }
        }),
        json!({
            "id": "chatBackdropChain", "tier": "critical", "scope": "shell", "sinceHostVersion": "2.33.0",
            "affectedModules": ["style.css", "ui-runtime.js", "home-ripple-host.js", "conv-aura.js"],
            "primary": { "selector": ".agy-shell, [data-testid=\"chat-backdrop-root\"]" },
            "fallback": { "selector": "body.theme-standalone, body.monaco-workbench" },
            "structural": { "selector": ".agy-layout-vars", "fragile": true }
        }),
        json!({
            "id": "stepPlan", "tier": "optional", "scope": "overlay", "sinceHostVersion": "2.34.0",
            "affectedModules": ["style.css", "ui-runtime.js", "vendor/thought-translator/thought-client.js"],
            "primary": { "selector": "[data-testid=\"step-plan\"], [data-testid=\"agent-plan-card\"]" },
            "fallback": { "selector": "[data-testid*=\"thought\"], [data-testid*=\"plan-step\"]" },
            "structural": { "selector": "[data-testid=\"conversation-view\"] details", "fragile": true }
        }),
        json!({
            "id": "sideQuestionButton", "tier": "optional", "scope": "overlay", "sinceHostVersion": "2.35.0",
            "affectedModules": ["context-menu-btw.js", "ui-runtime.js"],
            "primary": { "selector": "[data-testid=\"side-question-button\"], [data-testid=\"btw-button\"]" },
            "fallback": { "selector": "button[aria-label*=\"side question\" i], button[aria-label*=\"/btw\" i]" },
            "structural": { "selector": "[data-testid=\"composer-footer\"] button[title*=\"btw\" i]", "fragile": true }
        }),
        json!({
            "id": "mainContentBody", "tier": "critical", "scope": "shell", "sinceHostVersion": "2.33.0",
            "affectedModules": ["style.css", "ui-runtime.js", "home-studio-panel.js", "host-workbench-enhancer.js"],
            "primary": { "selector": "[data-testid=\"main-content-body\"], [data-testid=\"pane-titlebar-toolbar\"]" },
            "fallback": { "selector": ".agy-shell main, .agy-home, .agy-shell .surface-glass" },
            "structural": { "selector": ".agy-shell > div", "fragile": true }
        }),
    ]
}

fn read_prop_or_undefined<'a>(obj: &'a Value, key: &str) -> Result<&'a Value, String> {
    match obj {
        Value::Object(m) => Ok(m.get(key).unwrap_or(&Value::Null)),
        Value::Array(_) => Ok(&Value::Null),
        _ => Err(format!(
            "TypeError: Cannot read properties of non-object (reading '{key}')"
        )),
    }
}

/// Port of `buildLiveProbeExpression` (`src/compat/host-selectors.cjs:195`).
pub fn build_live_probe_expression(contracts: Value, opts: Value) -> Result<Value, String> {
    let contract_list = if crate::js::is_undefined(&contracts) {
        default_host_selector_contracts()
    } else if contracts.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'map')".into());
    } else if let Value::Array(arr) = contracts {
        arr
    } else {
        return Err("TypeError: contracts.map is not a function".into());
    };

    let mut mapped = Vec::with_capacity(contract_list.len());
    for c in &contract_list {
        let primary_obj = match c.get("primary") {
            Some(v) if !v.is_null() && !crate::js::is_undefined(v) => v,
            _ => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'selector')".into(),
                );
            }
        };
        let fallback_obj = match c.get("fallback") {
            Some(v) if !v.is_null() && !crate::js::is_undefined(v) => v,
            _ => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'selector')".into(),
                );
            }
        };
        let structural_obj = match c.get("structural") {
            Some(v) if !v.is_null() && !crate::js::is_undefined(v) => v,
            _ => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'selector')".into(),
                );
            }
        };

        let primary_sel = read_prop_or_undefined(primary_obj, "selector")?;
        let fallback_sel = read_prop_or_undefined(fallback_obj, "selector")?;
        let structural_sel = read_prop_or_undefined(structural_obj, "selector")?;

        let scope = match c.get("scope") {
            Some(v)
                if !v.is_null()
                    && !crate::js::is_undefined(v)
                    && v != &Value::Bool(false)
                    && v != &Value::String(String::new()) =>
            {
                v.clone()
            }
            _ => Value::String("shell".into()),
        };
        let structural_fragile = structural_obj.get("fragile") != Some(&Value::Bool(false));

        let mut item = serde_json::Map::new();
        if let Some(v) = c.get("id")
            && !crate::js::is_undefined(v)
        {
            item.insert("id".into(), v.clone());
        }
        if let Some(v) = c.get("tier")
            && !crate::js::is_undefined(v)
        {
            item.insert("tier".into(), v.clone());
        }
        item.insert("scope".into(), scope);
        if let Some(v) = c.get("sinceHostVersion")
            && !crate::js::is_undefined(v)
        {
            item.insert("sinceHostVersion".into(), v.clone());
        }
        if let Some(v) = c.get("affectedModules")
            && !crate::js::is_undefined(v)
        {
            item.insert("affectedModules".into(), v.clone());
        }
        if !crate::js::is_undefined(primary_sel) && primary_sel != &Value::Null {
            item.insert("primary".into(), primary_sel.clone());
        } else if primary_obj
            .as_object()
            .is_some_and(|m| m.contains_key("selector"))
            && primary_sel == &Value::Null
        {
            item.insert("primary".into(), Value::Null);
        }
        if !crate::js::is_undefined(fallback_sel) && fallback_sel != &Value::Null {
            item.insert("fallback".into(), fallback_sel.clone());
        } else if fallback_obj
            .as_object()
            .is_some_and(|m| m.contains_key("selector"))
            && fallback_sel == &Value::Null
        {
            item.insert("fallback".into(), Value::Null);
        }
        if !crate::js::is_undefined(structural_sel) && structural_sel != &Value::Null {
            item.insert("structural".into(), structural_sel.clone());
        } else if structural_obj
            .as_object()
            .is_some_and(|m| m.contains_key("selector"))
            && structural_sel == &Value::Null
        {
            item.insert("structural".into(), Value::Null);
        }
        item.insert("structuralFragile".into(), Value::Bool(structural_fragile));
        mapped.push(Value::Object(item));
    }

    let shell_only = if opts.is_null() {
        return Err(
            "TypeError: Cannot read properties of null (reading 'snapshotShellOnly')".into(),
        );
    } else if crate::js::is_undefined(&opts) {
        false
    } else if let Value::Object(m) = opts {
        m.get("snapshotShellOnly") == Some(&Value::Bool(true))
    } else {
        false
    };

    let payload = serde_json::to_string(&mapped).map_err(|e| e.to_string())?;
    let shell_only_flag = if shell_only { "true" } else { "false" };
    Ok(Value::String(format!(
        "(() => {{\n  const contracts = {payload}, shellOnly = {shell_only_flag};\n{PROBE_BODY_TEMPLATE}"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_default_probe_expression_with_13_contracts() {
        let out = build_live_probe_expression(crate::js::undefined(), crate::js::undefined())
            .expect("default probe builds");
        let s = out.as_str().expect("string output");
        assert!(s.contains("sidebarSplit"));
        assert!(s.contains("mainContentBody"));
        assert!(s.contains("shellOnly = false"));
    }

    #[test]
    fn rejects_null_contracts_or_opts() {
        assert!(build_live_probe_expression(Value::Null, Value::Null).is_err());
        assert!(build_live_probe_expression(crate::js::undefined(), Value::Null).is_err());
    }
}
