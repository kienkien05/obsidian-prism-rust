//! The Rust port of `src/config/` (`schema.cjs`).
//! Includes UTF-8 BOM stripping (PR #211) for native Rust config reads.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const CANONICAL_LANG_VALUES: &[&str] = &[
    "auto", "zh-CN", "zh-TW", "en", "ja", "ko", "es", "fr", "de", "tr",
];
const ON_OFF_VALUES: &[&str] = &["on", "off"];
const AUTO_ON_OFF_VALUES: &[&str] = &["auto", "on", "off"];

enum SchemaRule {
    Enum {
        values: &'static [&'static str],
        mascot_custom: bool,
    },
    Bool {
        strict_boolean: bool,
    },
    String {
        max_len: usize,
    },
    Integer {
        min: i64,
        max: i64,
    },
}

fn schema_rule(key: &str) -> Option<SchemaRule> {
    Some(match key {
        "language" | "lang" => SchemaRule::Enum {
            values: CANONICAL_LANG_VALUES,
            mascot_custom: false,
        },
        "palette" => SchemaRule::Enum {
            values: &["host", "obsidian", "warm", "claude"],
            mascot_custom: false,
        },
        "lightPreset" => SchemaRule::Enum {
            values: &["crystal", "alabaster"],
            mascot_custom: false,
        },
        "darkAuraStyle" => SchemaRule::Enum {
            values: &["prism", "neon"],
            mascot_custom: false,
        },
        "motionLevel" => SchemaRule::Enum {
            values: &["off", "subtle", "standard", "ultra"],
            mascot_custom: false,
        },
        "performanceMode" => SchemaRule::Enum {
            values: &["balanced", "performance", "quality", "auto", "eco"],
            mascot_custom: false,
        },
        "ignoreReducedMotion" | "sidebarCompact" | "codeLigatures" | "autoArchiveOnExit" => {
            SchemaRule::Bool {
                strict_boolean: false,
            }
        }
        "targetFps" => SchemaRule::Enum {
            values: &["60", "120", "180", "native"],
            mascot_custom: false,
        },
        "telemetryModule" | "effortSliderModule" | "hostLocalization" => SchemaRule::Enum {
            values: AUTO_ON_OFF_VALUES,
            mascot_custom: false,
        },
        "telemetryQuotaMode" => SchemaRule::Enum {
            values: &["compact", "both"],
            mascot_custom: false,
        },
        "effortMemory" | "ripple" | "composer" | "sidebar" | "projectPartitions" | "omniModule"
        | "sidebarStudio" | "autoUpdate" => SchemaRule::Enum {
            values: ON_OFF_VALUES,
            mascot_custom: false,
        },
        "periodicModelPicker" => SchemaRule::Enum {
            values: &["standard", "keyboard3d", "off"],
            mascot_custom: false,
        },
        "thoughtTranslate" => SchemaRule::Enum {
            values: &["off", "machine", "ai"],
            mascot_custom: false,
        },
        "thoughtTrigger" => SchemaRule::Enum {
            values: &["preload", "expand"],
            mascot_custom: false,
        },
        "homeLayout" | "homeMode" => SchemaRule::Enum {
            values: &["studio", "classic", "off"],
            mascot_custom: false,
        },
        "homeRipple" | "homeGlow" | "composerRestyle" | "sidebarRestyle" | "smoothCaret"
        | "contextMenu" => SchemaRule::Bool {
            strict_boolean: false,
        },
        "convRipple" => SchemaRule::Enum {
            values: &["off", "subtle", "medium", "full"],
            mascot_custom: false,
        },
        "placeholderStyle" | "promptStyle" => SchemaRule::Enum {
            values: &["studio", "host"],
            mascot_custom: false,
        },
        "mascot" => SchemaRule::Enum {
            values: &["crab", "minis", "quad", "quad-minis", "dual", "off"],
            mascot_custom: true,
        },
        "logoInk" => SchemaRule::Enum {
            values: &["accent", "foreground"],
            mascot_custom: false,
        },
        "sidebarNavFold" => SchemaRule::Enum {
            values: &["off", "on"],
            mascot_custom: false,
        },
        "scrollBottomMotion" => SchemaRule::Enum {
            values: &["smooth", "instant"],
            mascot_custom: false,
        },
        "accentTone" => SchemaRule::Enum {
            values: &["follow", "cobalt", "iris", "amber", "mono"],
            mascot_custom: false,
        },
        "cornerStyle" => SchemaRule::Enum {
            values: &["sharp", "balanced", "soft"],
            mascot_custom: false,
        },
        "chatFont" => SchemaRule::Enum {
            values: &[
                "default",
                "system-sans",
                "noto-sans",
                "inter",
                "harmony",
                "custom",
            ],
            mascot_custom: false,
        },
        "codeFont" => SchemaRule::Enum {
            values: &["default", "jetbrains", "cascadia", "sfmono", "custom"],
            mascot_custom: false,
        },
        "chatFontCustom" | "codeFontCustom" => SchemaRule::String { max_len: 160 },
        "ambientIntensity" => SchemaRule::Enum {
            values: &["0", "35", "70", "100"],
            mascot_custom: false,
        },
        "darkAura" => SchemaRule::Enum {
            values: &["subtle", "balanced", "vivid"],
            mascot_custom: false,
        },
        "thoughtView" => SchemaRule::Enum {
            values: &["immersive", "bilingual"],
            mascot_custom: false,
        },
        "linkTarget" => SchemaRule::Enum {
            values: &["builtin", "external"],
            mascot_custom: false,
        },
        "updateChannel" => SchemaRule::Enum {
            values: &["stable", "beta"],
            mascot_custom: false,
        },
        "pollIntervalMs" => SchemaRule::Integer {
            min: 500,
            max: 60000,
        },
        "autoPromptCdpRelaunch" | "autoRelaunchOnBareLaunch" => SchemaRule::Bool {
            strict_boolean: true,
        },
        _ => return None,
    })
}

/// Strip UTF-8 BOM if present (`PR #211` fix for Windows config files).
pub(crate) fn strip_utf8_bom(raw: &str) -> &str {
    raw.strip_prefix('\u{FEFF}').unwrap_or(raw)
}

fn normalize_mascot_str(s: &str) -> Option<String> {
    if s == "dual" {
        return Some("crab".into());
    }
    if matches!(s, "off" | "crab" | "minis" | "quad" | "quad-minis") {
        return Some(s.into());
    }
    let rest = s.strip_prefix("r:")?;
    if rest.is_empty() {
        return None;
    }
    let (body, minis) = match rest.strip_suffix("+m") {
        Some(b) => (b, true),
        None => (rest, false),
    };
    let mut counts = [0u8; 4]; // c, k, d, w
    let mut seen = [false; 4];
    let mut raw_total = 0u32;
    let mut total = 0u32;

    if !body.is_empty() {
        for tok in body.split(',') {
            let mut chars = tok.chars();
            let sp = chars.next()?;
            let digit_str = chars.as_str();
            if digit_str.len() != 1 {
                return None;
            }
            let cnt = digit_str.as_bytes()[0].checked_sub(b'0')?;
            if cnt > 4 {
                return None;
            }
            let idx = match sp {
                'c' => 0,
                'k' => 1,
                'd' => 2,
                'w' => 3,
                _ => return None,
            };
            if seen[idx] {
                return None;
            }
            seen[idx] = true;
            raw_total += u32::from(cnt);
            let clamped = u8::from(cnt > 0);
            counts[idx] = clamped;
            total += u32::from(clamped);
        }
    }

    if raw_total > 6 || total > 4 {
        return None;
    }
    if total == 0 && !minis {
        return Some("off".into());
    }
    if counts == [1, 1, 0, 0] {
        return Some(if minis { "minis" } else { "crab" }.into());
    }
    if counts == [1, 1, 1, 1] {
        return Some(if minis { "quad-minis" } else { "quad" }.into());
    }
    let species = ['c', 'k', 'd', 'w'];
    let parts: Vec<String> = species
        .iter()
        .zip(counts.iter())
        .filter(|&(_, &c)| c > 0)
        .map(|(&sp, &c)| format!("{sp}{c}"))
        .collect();
    Some(format!(
        "r:{}{}",
        parts.join(","),
        if minis { "+m" } else { "" }
    ))
}

/// Port of `normalizeMascotConfigValue` (`src/config/schema.cjs:20`).
pub fn normalize_mascot_config_value(raw: Value) -> Result<Value, String> {
    let _ = strip_utf8_bom("");
    match raw {
        Value::String(s) => Ok(match normalize_mascot_str(&s) {
            Some(v) => Value::String(v),
            None => Value::Null,
        }),
        _ => Ok(Value::Null),
    }
}

/// Port of `validateConfigEntry` (`src/config/schema.cjs:152`).
pub fn validate_config_entry(key: Value, value: Value) -> Result<Value, String> {
    let key_str = match key.as_str() {
        Some(k) => k,
        None => return Ok(Value::Bool(false)),
    };
    let Some(rule) = schema_rule(key_str) else {
        return Ok(Value::Bool(false));
    };
    let ok = match rule {
        SchemaRule::Enum {
            values,
            mascot_custom,
        } => {
            if mascot_custom {
                value.as_str().and_then(normalize_mascot_str).is_some()
            } else {
                value.as_str().is_some_and(|s| values.contains(&s))
            }
        }
        SchemaRule::Bool { strict_boolean } => {
            if strict_boolean {
                value.is_boolean()
            } else {
                value.is_boolean() || matches!(value.as_str(), Some("on" | "off"))
            }
        }
        SchemaRule::String { max_len } => value.as_str().is_some_and(|s| {
            s.encode_utf16().count() <= max_len && !s.contains(['\0', '\r', '\n'])
        }),
        SchemaRule::Integer { min, max } => match &value {
            Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    i >= min && i <= max
                } else if let Some(f) = n.as_f64() {
                    f.is_finite() && f.fract() == 0.0 && f >= (min as f64) && f <= (max as f64)
                } else {
                    false
                }
            }
            _ => false,
        },
    };
    Ok(Value::Bool(ok))
}

/// Port of `isPerformanceModeExplicit` (`src/config/schema.cjs:178`).
pub fn is_performance_mode_explicit(raw_config: Value) -> Result<Value, String> {
    let ok = raw_config
        .as_object()
        .and_then(|m| m.get("performanceMode"))
        .and_then(|v| v.as_str())
        .is_some_and(|s| {
            matches!(
                s.trim().to_ascii_lowercase().as_str(),
                "performance" | "eco" | "balanced" | "quality"
            )
        });
    Ok(Value::Bool(ok))
}

/// Port of `wasPerformanceModeAuto` (`src/config/schema.cjs:187`).
pub fn was_performance_mode_auto(config: Value) -> Result<Value, String> {
    // JS tracks object identity in a WeakSet; stateless values across FFI have no WeakSet handle.
    let _ = config;
    Ok(Value::Bool(false))
}

fn is_false_like(v: &Value) -> bool {
    match v {
        Value::Bool(false) => true,
        Value::String(s) => {
            let t = s.trim();
            t.eq_ignore_ascii_case("off") || t.eq_ignore_ascii_case("false")
        }
        _ => false,
    }
}

/// Port of `reconcileConfigAliases` (`src/config/schema.cjs:191`).
pub fn reconcile_config_aliases(raw: Value) -> Result<Value, String> {
    let mut out: Map<String, Value> = match raw {
        Value::Object(m) if !crate::js::is_undefined(&Value::Object(m.clone())) => m,
        Value::Array(arr) => {
            let mut m = Map::new();
            for (idx, v) in arr.into_iter().enumerate() {
                m.insert(idx.to_string(), v);
            }
            m
        }
        _ => Map::new(),
    };

    for (primary, alias) in [
        ("language", "lang"),
        ("homeLayout", "homeMode"),
        ("placeholderStyle", "promptStyle"),
    ] {
        if let Some(v) = out.get(primary).cloned() {
            out.insert(alias.into(), v);
        } else if let Some(v) = out.get(alias).cloned() {
            out.insert(primary.into(), v);
        }
    }

    if let Some(lang) = out.get("language").and_then(|v| v.as_str()) {
        let low = lang.trim().to_ascii_lowercase().replace('_', "-");
        if low == "yue" || low.starts_with("yue-") || low == "zh-yue" || low.contains("cantonese") {
            out.insert("language".into(), Value::String("zh-CN".into()));
            out.insert("lang".into(), Value::String("zh-CN".into()));
        }
    }

    for (bool_key, on_off_key) in [
        ("homeRipple", "ripple"),
        ("composerRestyle", "composer"),
        ("sidebarRestyle", "sidebar"),
    ] {
        if let Some(v) = out.get(bool_key) {
            let on = !is_false_like(v);
            out.insert(bool_key.into(), Value::Bool(on));
            out.insert(
                on_off_key.into(),
                Value::String(if on { "on" } else { "off" }.into()),
            );
        } else if let Some(v) = out.get(on_off_key) {
            let on = !is_false_like(v);
            out.insert(bool_key.into(), Value::Bool(on));
            out.insert(
                on_off_key.into(),
                Value::String(if on { "on" } else { "off" }.into()),
            );
        }
    }

    if let Some(cr) = out.get("convRipple").cloned() {
        match cr {
            Value::Bool(true) => {
                out.insert("convRipple".into(), Value::String("medium".into()));
            }
            Value::Bool(false) => {
                out.insert("convRipple".into(), Value::String("off".into()));
            }
            Value::String(s) => {
                let low = s.trim().to_ascii_lowercase();
                if low == "true" || low == "on" {
                    out.insert("convRipple".into(), Value::String("medium".into()));
                } else if low == "false" || low == "off" {
                    out.insert("convRipple".into(), Value::String("off".into()));
                } else if matches!(low.as_str(), "subtle" | "medium" | "full") {
                    out.insert("convRipple".into(), Value::String(low));
                }
            }
            _ => {}
        }
    }

    if let Some(pp) = out.get("periodicModelPicker").cloned() {
        match pp {
            Value::Bool(true) => {
                out.insert(
                    "periodicModelPicker".into(),
                    Value::String("standard".into()),
                );
            }
            Value::Bool(false) => {
                out.insert("periodicModelPicker".into(), Value::String("off".into()));
            }
            Value::String(s) => {
                let low = s.trim().to_ascii_lowercase();
                if matches!(low.as_str(), "true" | "on" | "2d" | "lowpower" | "standard") {
                    out.insert(
                        "periodicModelPicker".into(),
                        Value::String("standard".into()),
                    );
                } else if matches!(low.as_str(), "3d" | "keyboard3d") {
                    out.insert(
                        "periodicModelPicker".into(),
                        Value::String("keyboard3d".into()),
                    );
                } else if matches!(low.as_str(), "false" | "off") {
                    out.insert("periodicModelPicker".into(), Value::String("off".into()));
                }
            }
            _ => {}
        }
    }

    for (key, strict_on) in [
        ("ignoreReducedMotion", true),
        ("homeGlow", false),
        ("sidebarCompact", true),
        ("smoothCaret", false),
        ("contextMenu", false),
        ("codeLigatures", true),
        ("autoArchiveOnExit", true),
    ] {
        if let Some(Value::String(s)) = out.get(key) {
            let b = if strict_on {
                s == "on" || s == "true"
            } else {
                s != "off" && s != "false"
            };
            out.insert(key.into(), Value::Bool(b));
        }
    }

    for key in [
        "telemetryModule",
        "effortSliderModule",
        "effortMemory",
        "sidebarNavFold",
        "projectPartitions",
        "omniModule",
        "sidebarStudio",
        "autoUpdate",
    ] {
        if let Some(Value::Bool(b)) = out.get(key) {
            out.insert(
                key.into(),
                Value::String(if *b { "on" } else { "off" }.into()),
            );
        }
    }

    if let Some(Value::String(s)) = out.get("palette")
        && s == "claude"
    {
        out.insert("palette".into(), Value::String("warm".into()));
    }
    if let Some(Value::String(s)) = out.get("performanceMode") {
        if s == "auto" {
            out.insert("performanceMode".into(), Value::String("balanced".into()));
        } else if s == "eco" {
            out.insert(
                "performanceMode".into(),
                Value::String("performance".into()),
            );
        }
    }

    if let Some(Value::String(s)) = out.get("mascot")
        && let Some(norm) = normalize_mascot_str(s)
    {
        out.insert("mascot".into(), Value::String(norm));
    }

    for str_key in ["chatFontCustom", "codeFontCustom"] {
        if let Some(v) = out.get(str_key) {
            let cleaned = match v.as_str() {
                Some(s) => {
                    let stripped = s.replace(['\0', '\r', '\n'], "");
                    let mut utf16: Vec<u16> = stripped.encode_utf16().take(160).collect();
                    // Avoid splitting a surrogate pair when truncating at 160 code units.
                    if utf16.len() == 160 && (0xD800..=0xDBFF).contains(&utf16[159]) {
                        utf16.pop();
                    }
                    String::from_utf16_lossy(&utf16)
                }
                None => String::new(),
            };
            out.insert(str_key.into(), Value::String(cleaned));
        }
    }

    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_reconciles_aliases_and_mascot() {
        assert_eq!(
            normalize_mascot_config_value(Value::String("dual".into())).unwrap(),
            Value::String("crab".into())
        );
        assert_eq!(
            normalize_mascot_config_value(Value::String("r:c1,w2+m".into())).unwrap(),
            Value::String("r:c1,w1+m".into())
        );
        assert_eq!(
            validate_config_entry(Value::String("pollIntervalMs".into()), Value::from(2500))
                .unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            validate_config_entry(Value::String("pollIntervalMs".into()), Value::from(100))
                .unwrap(),
            Value::Bool(false)
        );
        let rec = reconcile_config_aliases(
            serde_json::json!({"lang":"yue-HK","ripple":"off","palette":"claude"}),
        )
        .unwrap();
        assert_eq!(rec["language"], "zh-CN");
        assert_eq!(rec["homeRipple"], false);
        assert_eq!(rec["palette"], "warm");
        assert_eq!(strip_utf8_bom("\u{FEFF}{\"a\":1}"), "{\"a\":1}");
    }
}
