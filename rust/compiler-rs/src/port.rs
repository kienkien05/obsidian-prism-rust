//! The Rust port of `src/compiler/` (pure GLSL minifier, cache validators, tokenizer/locale helpers).

#![forbid(unsafe_code)]

use serde_json::Value;
use std::collections::{HashMap, HashSet};

const BUNDLE_CACHE_SCHEMA_VERSION: u64 = 2;
const BUNDLE_CACHE_MAX_EXPR_BYTES: usize = 2 * 1024 * 1024;
const BUNDLE_CACHE_MAX_BOOTCFG_BYTES: usize = 64 * 1024;
const CHANNEL_CACHE_MAX_PAYLOAD_BYTES: usize = 2 * 1024 * 1024;
const BUNDLE_CACHE_SHARD_DIRNAME: &str = ".bundle-cache";

const CHANNEL_NAMES: &[&str] = &[
    "omni",
    "sidebar",
    "hostI18n",
    "swarmI18n",
    "thought",
    "inlineDiff",
    "wallpaper",
    "periodicPicker",
    "settings",
    "mascot",
    "suggester",
    "homeStudio",
    "telemetry",
    "effortSlider",
    "workbenchEnhancer",
    "contextMenu",
    "projectPartitions",
];

// ---------------------------------------------------------------------------
// Shared JS helpers + SHA-256 + FNV-1a
// ---------------------------------------------------------------------------

fn is_special_num_falsy(val: &Value) -> bool {
    if let Some(obj) = val.as_object()
        && obj.len() == 1
        && let Some(Value::String(tag)) = obj.get("$num")
    {
        return tag == "NaN" || tag == "-0";
    }
    false
}

fn is_js_truthy(val: &Value) -> bool {
    if crate::js::is_undefined(val) || is_special_num_falsy(val) {
        return false;
    }
    match val {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(map) => {
            if map.len() == 1
                && let Some(Value::Array(units)) = map.get("$utf16")
            {
                return !units.is_empty();
            }
            true
        }
    }
}

fn js_to_string(val: &Value) -> String {
    if crate::js::is_undefined(val) {
        return "undefined".to_string();
    }
    match val {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => format_js_number(n),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                if item.is_null() || crate::js::is_undefined(item) {
                    String::new()
                } else {
                    js_to_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(map) => {
            if map.len() == 1
                && let Some(Value::String(tag)) = map.get("$num")
            {
                return if tag == "-0" {
                    "0".to_string()
                } else {
                    tag.clone()
                };
            }
            if let Some(units) = crate::js::string_units(val) {
                return String::from_utf16_lossy(&units);
            }
            // recorded-literal: standard JS Object.prototype.toString default for plain objects
            "[object Object]".to_string()
        }
    }
}

fn js_or_empty_string(val: &Value) -> String {
    if !is_js_truthy(val) {
        String::new()
    } else {
        js_to_string(val)
    }
}

fn as_plain_string(val: &Value) -> Option<String> {
    if let Value::String(s) = val {
        return Some(s.clone());
    }
    if let Some(units) = crate::js::string_units(val) {
        return Some(String::from_utf16_lossy(&units));
    }
    None
}

fn is_plain_object(val: &Value) -> Option<&serde_json::Map<String, Value>> {
    let map = val.as_object()?;
    if crate::js::is_undefined(val)
        || crate::js::string_units(val).is_some()
        || (map.len() == 1 && map.contains_key("$num"))
    {
        return None;
    }
    Some(map)
}

fn format_js_number(n: &serde_json::Number) -> String {
    if let Some(i) = n.as_i64() {
        return i.to_string();
    }
    if let Some(u) = n.as_u64() {
        return u.to_string();
    }
    let raw = n.to_string();
    let s = raw.strip_suffix(".0").unwrap_or(&raw);
    if let Some((mantissa, exp)) = s.split_once('e')
        && !exp.starts_with('+')
        && !exp.starts_with('-')
    {
        return format!("{mantissa}e+{exp}");
    }
    s.to_string()
}

fn json_stringify_container(val: &Value) -> String {
    match val {
        Value::Number(n) => format_js_number(n),
        Value::Array(items) => {
            let mut out = String::from("[");
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                if crate::js::is_undefined(item) {
                    out.push_str("null");
                } else {
                    out.push_str(&json_stringify_container(item));
                }
            }
            out.push(']');
            out
        }
        Value::Object(map) => {
            if map.len() == 1
                && let Some(Value::String(tag)) = map.get("$num")
            {
                return if tag == "-0" {
                    "0".to_string()
                } else {
                    "null".to_string()
                };
            }
            let mut out = String::from("{");
            let mut first = true;
            for (k, v) in map {
                if crate::js::is_undefined(v) {
                    continue;
                }
                if !first {
                    out.push(',');
                }
                first = false;
                out.push_str(&serde_json::to_string(k).unwrap_or_default());
                out.push(':');
                out.push_str(&json_stringify_container(v));
            }
            out.push('}');
            out
        }
        _ => serde_json::to_string(val).unwrap_or_else(|_| "null".to_string()),
    }
}

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity((data.len() + 9 + 63) & !63);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while (msg.len() + 8) % 64 != 0 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        let next = [a, b, c, d, e, f, g, hh];
        for i in 0..8 {
            h[i] = h[i].wrapping_add(next[i]);
        }
    }
    let mut hex = String::with_capacity(64);
    for word in h {
        hex.push_str(&format!("{word:08x}"));
    }
    hex
}

fn compute_hash_str(text: &str) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut h: u32 = 2_166_136_261;
    for unit in text.encode_utf16() {
        h ^= u32::from(unit);
        h = h.wrapping_mul(16_777_619);
    }
    if h == 0 {
        return "0".to_string();
    }
    let mut buf = Vec::new();
    while h > 0 {
        buf.push(DIGITS[(h % 36) as usize]);
        h /= 36;
    }
    buf.reverse();
    String::from_utf8(buf).expect("ascii base36")
}

fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_code_hash(s: &str) -> bool {
    (1..=16).contains(&s.len()) && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'z'))
}

fn resolve_path_native(input: &str) -> String {
    std::fs::canonicalize(input)
        .or_else(|_| std::env::current_dir().map(|cwd| cwd.join(input)))
        .map(|p| {
            let s = p.to_string_lossy().into_owned();
            s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
        })
        .unwrap_or_else(|_| input.to_string())
}

// ---------------------------------------------------------------------------
// Ported `cache-validate.cjs` functions
// ---------------------------------------------------------------------------

/// Port of `resolveBundleCachePathOption` (`src/compiler/cache-validate.cjs:83`).
pub fn resolve_bundle_cache_path_option(opts: Value) -> Result<Value, String> {
    if let Some(m) = opts.as_object() {
        if let Some(cp) = m.get("cachePath")
            && (*cp == Value::Bool(false) || cp.is_null())
        {
            return Ok(Value::Null);
        }
        if m.get("noDiskCache") == Some(&Value::Bool(true)) {
            return Ok(Value::Null);
        }
        if let Some(cp) = m.get("cachePath").and_then(as_plain_string) {
            let trimmed = cp.trim();
            return Ok(if trimmed.is_empty() {
                Value::Null
            } else {
                Value::String(resolve_path_native(trimmed))
            });
        }
    }
    if let Ok(env_raw) = std::env::var("AG_PRISM_BUNDLE_CACHE_PATH") {
        let trimmed = env_raw.trim();
        if !trimmed.is_empty() {
            if matches!(
                trimmed.to_ascii_lowercase().as_str(),
                "0" | "off" | "false" | "none"
            ) {
                return Ok(Value::Null);
            }
            return Ok(Value::String(resolve_path_native(trimmed)));
        }
    }
    Ok(Value::Null)
}

/// Port of `isShardedCachePath` (`src/compiler/cache-validate.cjs:34`).
pub fn is_sharded_cache_path(cache_path: Value, opts: Value) -> Result<Value, String> {
    let Some(cp) = as_plain_string(&cache_path) else {
        return Ok(Value::Bool(false));
    };
    if cp.is_empty() {
        return Ok(Value::Bool(false));
    }
    if let Some(m) = is_plain_object(&opts)
        && let Some(sharded) = m.get("sharded")
    {
        if *sharded == Value::Bool(true) {
            return Ok(Value::Bool(true));
        }
        if *sharded == Value::Bool(false) {
            return Ok(Value::Bool(false));
        }
    }
    let clean = cp.replace('/', "\\");
    let trimmed = clean.trim_end_matches('\\');
    let base = trimmed
        .rsplit('\\')
        .next()
        .unwrap_or(trimmed)
        .to_ascii_lowercase();
    Ok(Value::Bool(
        base == BUNDLE_CACHE_SHARD_DIRNAME || base == "bundle-cache",
    ))
}

fn channel_cache_format_str(name: &str) -> Option<&'static str> {
    match name {
        "omni" | "sidebar" | "inlineDiff" => Some("minCode"),
        "hostI18n" | "swarmI18n" => Some("runtimeAndDict"),
        "thought" | "wallpaper" | "suggester" => Some("clientAndUi"),
        "periodicPicker" | "settings" | "mascot" | "homeStudio" | "telemetry" | "effortSlider"
        | "workbenchEnhancer" | "contextMenu" | "projectPartitions" => Some("minRuntime"),
        "periodicPickerStub" | "periodicPicker2d" => Some("minRuntime"),
        _ => None,
    }
}

/// Port of `resolveChannelCacheFormat` (`src/compiler/cache-validate.cjs:42`).
pub fn resolve_channel_cache_format(channel_name: Value) -> Result<Value, String> {
    let Some(name) = as_plain_string(&channel_name) else {
        return Ok(Value::Null);
    };
    Ok(match channel_cache_format_str(&name) {
        Some(fmt) => Value::String(fmt.to_string()),
        None => Value::Null,
    })
}

/// Port of `resolveChannelShardFilename` (`src/compiler/cache-validate.cjs:52`).
pub fn resolve_channel_shard_filename(channel_name: Value) -> Result<Value, String> {
    let Some(name) = as_plain_string(&channel_name) else {
        return Ok(Value::String(String::new()));
    };
    if name == "periodicPickerStub" {
        return Ok(Value::String("ch-periodicPicker-stub.json".to_string()));
    }
    if name == "periodicPicker2d" {
        return Ok(Value::String("ch-periodicPicker-2d.json".to_string()));
    }
    if CHANNEL_NAMES.contains(&name.as_str()) {
        return Ok(Value::String(format!("ch-{name}.json")));
    }
    Ok(Value::String(String::new()))
}

/// Port of `resolveChannelStatsKey` (`src/compiler/cache-validate.cjs:60`).
pub fn resolve_channel_stats_key(channel_name: Value) -> Result<Value, String> {
    if matches!(
        channel_name.as_str(),
        Some("periodicPickerStub") | Some("periodicPicker2d")
    ) {
        return Ok(Value::String("periodicPicker".to_string()));
    }
    Ok(channel_name)
}

/// Port of `computeSourceStatsBinding` (`src/compiler/cache-validate.cjs:67`).
pub fn compute_source_stats_binding(
    plugin_version: Value,
    scope_key: Value,
    source_hash: Value,
    source_stats: Value,
) -> Result<Value, String> {
    let stats_json = if is_js_truthy(&source_stats) {
        json_stringify_container(&source_stats)
    } else {
        "[]".to_string()
    };
    let payload = format!(
        "{BUNDLE_CACHE_SCHEMA_VERSION}\0{}\0{}\0{}\0{stats_json}",
        js_or_empty_string(&plugin_version),
        js_or_empty_string(&scope_key),
        js_or_empty_string(&source_hash),
    );
    Ok(Value::String(sha256_hex(payload.as_bytes())))
}

/// Port of `isValidSourceStatsArray` (`src/compiler/cache-validate.cjs:73`).
pub fn is_valid_source_stats_array(stats: Value) -> Result<Value, String> {
    let Some(arr) = stats.as_array() else {
        return Ok(Value::Bool(false));
    };
    if arr.is_empty() || arr.len() > 256 {
        return Ok(Value::Bool(false));
    }
    for item in arr {
        let Some(tuple) = item.as_array() else {
            return Ok(Value::Bool(false));
        };
        if tuple.len() != 4 {
            return Ok(Value::Bool(false));
        }
        let Some(name) = as_plain_string(&tuple[0]) else {
            return Ok(Value::Bool(false));
        };
        if name.is_empty() {
            return Ok(Value::Bool(false));
        }
        for n in &tuple[1..4] {
            if !n.as_f64().is_some_and(f64::is_finite) {
                return Ok(Value::Bool(false));
            }
        }
    }
    Ok(Value::Bool(true))
}

fn is_valid_bundle_base_template_impl(parsed: &Value, skip_sha256: bool) -> bool {
    let Some(map) = is_plain_object(parsed) else {
        return false;
    };
    let Some(code_hash) = map.get("codeHash").and_then(as_plain_string) else {
        return false;
    };
    if !is_code_hash(&code_hash) {
        return false;
    }
    let Some(base_prefix) = map.get("basePrefix").and_then(as_plain_string) else {
        return false;
    };
    if base_prefix.is_empty() {
        return false;
    }
    let Some(base_suffix) = map.get("baseSuffix").and_then(as_plain_string) else {
        return false;
    };
    if base_suffix.is_empty() {
        return false;
    }
    let Some(base_sha) = map.get("baseSha256").and_then(as_plain_string) else {
        return false;
    };
    if !is_sha256_hex(&base_sha) {
        return false;
    }
    let total_bytes = base_prefix.len() + base_suffix.len();
    if total_bytes == 0 || total_bytes > BUNDLE_CACHE_MAX_EXPR_BYTES {
        return false;
    }
    let code_hash_json = serde_json::to_string(&code_hash).unwrap_or_default();
    if !base_suffix.contains(&code_hash_json) {
        return false;
    }
    if !skip_sha256 && sha256_hex(format!("{base_prefix}\0{base_suffix}").as_bytes()) != base_sha {
        return false;
    }
    true
}

/// Port of `isValidBundleBaseTemplate` (`src/compiler/cache-validate.cjs:121`).
pub fn is_valid_bundle_base_template(parsed: Value, arg1: Value) -> Result<Value, String> {
    if arg1.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'skipSha256')".into());
    }
    let skip_sha256 = if crate::js::is_undefined(&arg1) {
        false
    } else {
        arg1.as_object()
            .and_then(|m| m.get("skipSha256"))
            .is_some_and(|v| *v == Value::Bool(true))
    };
    Ok(Value::Bool(is_valid_bundle_base_template_impl(
        &parsed,
        skip_sha256,
    )))
}

/// Port of `isValidBundleCacheEntry` (`src/compiler/cache-validate.cjs:143`).
pub fn is_valid_bundle_cache_entry(entry: Value, base_template: Value) -> Result<Value, String> {
    let Some(emap) = is_plain_object(&entry) else {
        return Ok(Value::Bool(false));
    };
    let Some(tmap) = is_plain_object(&base_template) else {
        return Ok(Value::Bool(false));
    };
    let Some(cfg_hash) = emap.get("configHash").and_then(as_plain_string) else {
        return Ok(Value::Bool(false));
    };
    if !is_sha256_hex(&cfg_hash) {
        return Ok(Value::Bool(false));
    }
    let Some(code_hash) = emap.get("codeHash").and_then(as_plain_string) else {
        return Ok(Value::Bool(false));
    };
    let Some(tmpl_code_hash) = tmap.get("codeHash").and_then(as_plain_string) else {
        return Ok(Value::Bool(false));
    };
    if !is_code_hash(&code_hash) || code_hash != tmpl_code_hash {
        return Ok(Value::Bool(false));
    }
    let Some(expr_sha) = emap.get("exprSha256").and_then(as_plain_string) else {
        return Ok(Value::Bool(false));
    };
    if !is_sha256_hex(&expr_sha) {
        return Ok(Value::Bool(false));
    }
    let Some(boot_cfg) = emap.get("bootCfgJson").and_then(as_plain_string) else {
        return Ok(Value::Bool(false));
    };
    if boot_cfg.is_empty() || boot_cfg.len() > BUNDLE_CACHE_MAX_BOOTCFG_BYTES {
        return Ok(Value::Bool(false));
    }
    let needle = format!(
        "\"codeHash\":{}",
        serde_json::to_string(&code_hash).unwrap_or_default()
    );
    if !boot_cfg.contains(&needle) {
        return Ok(Value::Bool(false));
    }
    let prefix = tmap.get("basePrefix").map(js_to_string).unwrap_or_default();
    let suffix = tmap.get("baseSuffix").map(js_to_string).unwrap_or_default();
    let assembled = format!("{prefix}{boot_cfg}{suffix}");
    if assembled.is_empty() || assembled.len() > BUNDLE_CACHE_MAX_EXPR_BYTES {
        return Ok(Value::Bool(false));
    }
    Ok(Value::Bool(sha256_hex(assembled.as_bytes()) == expr_sha))
}

fn contains_set_pref_ci(src: &str) -> bool {
    let b = src.as_bytes();
    let n = b"setprefvalue";
    b.len() >= n.len() && b.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
}

fn is_valid_channel_cache_entry_impl(channel_name: &str, entry: &Value) -> bool {
    let Some(emap) = is_plain_object(entry) else {
        return false;
    };
    let Some(source_hash) = emap.get("sourceHash").and_then(as_plain_string) else {
        return false;
    };
    if !is_sha256_hex(&source_hash) {
        return false;
    }
    let Some(code_hash) = emap.get("codeHash").and_then(as_plain_string) else {
        return false;
    };
    if !is_code_hash(&code_hash) {
        return false;
    }
    let Some(payload_sha) = emap.get("payloadSha256").and_then(as_plain_string) else {
        return false;
    };
    if !is_sha256_hex(&payload_sha) {
        return false;
    }
    let Some(fmt) = channel_cache_format_str(channel_name) else {
        return false;
    };
    match fmt {
        "minCode" => {
            let Some(min_code) = emap.get("minCode").and_then(as_plain_string) else {
                return false;
            };
            if min_code.is_empty() || min_code.len() > CHANNEL_CACHE_MAX_PAYLOAD_BYTES {
                return false;
            }
            if channel_name == "sidebar" && contains_set_pref_ci(&min_code) {
                return false;
            }
            if compute_hash_str(&min_code) != code_hash {
                return false;
            }
            sha256_hex(format!("{code_hash}\0{min_code}").as_bytes()) == payload_sha
        }
        "runtimeAndDict" => {
            let Some(min_rt) = emap.get("minRuntime").and_then(as_plain_string) else {
                return false;
            };
            let Some(dict_raw) = emap.get("dictRaw").and_then(as_plain_string) else {
                return false;
            };
            if min_rt.is_empty()
                || dict_raw.is_empty()
                || min_rt.len() + dict_raw.len() > CHANNEL_CACHE_MAX_PAYLOAD_BYTES
            {
                return false;
            }
            if compute_hash_str(&format!("{min_rt}:{dict_raw}")) != code_hash {
                return false;
            }
            sha256_hex(format!("{code_hash}\0{min_rt}\0{dict_raw}").as_bytes()) == payload_sha
        }
        "clientAndUi" => {
            let Some(min_cli) = emap.get("minClient").and_then(as_plain_string) else {
                return false;
            };
            let Some(min_ui) = emap.get("minSettingsUi").and_then(as_plain_string) else {
                return false;
            };
            if min_cli.is_empty()
                || min_ui.is_empty()
                || min_cli.len() + min_ui.len() > CHANNEL_CACHE_MAX_PAYLOAD_BYTES
            {
                return false;
            }
            if compute_hash_str(&format!("{min_cli}\n{min_ui}")) != code_hash {
                return false;
            }
            sha256_hex(format!("{code_hash}\0{min_cli}\0{min_ui}").as_bytes()) == payload_sha
        }
        "minRuntime" => {
            let Some(min_rt) = emap.get("minRuntime").and_then(as_plain_string) else {
                return false;
            };
            if min_rt.is_empty() || min_rt.len() > CHANNEL_CACHE_MAX_PAYLOAD_BYTES {
                return false;
            }
            if compute_hash_str(&min_rt) != code_hash {
                return false;
            }
            sha256_hex(format!("{code_hash}\0{min_rt}").as_bytes()) == payload_sha
        }
        _ => false,
    }
}

/// Port of `isValidChannelCacheEntry` (`src/compiler/cache-validate.cjs:174`).
pub fn is_valid_channel_cache_entry(channel_name: Value, entry: Value) -> Result<Value, String> {
    let Some(name) = as_plain_string(&channel_name) else {
        return Ok(Value::Bool(false));
    };
    Ok(Value::Bool(is_valid_channel_cache_entry_impl(
        &name, &entry,
    )))
}

/// Port of `extractValidChannelsMap` (`src/compiler/cache-validate.cjs:219`).
pub fn extract_valid_channels_map(raw_channels: Value) -> Result<Value, String> {
    let mut out = serde_json::Map::new();
    let Some(map) = is_plain_object(&raw_channels) else {
        return Ok(Value::Object(out));
    };
    for &name in CHANNEL_NAMES
        .iter()
        .chain(["periodicPickerStub", "periodicPicker2d"].iter())
    {
        if let Some(ent) = map.get(name)
            && is_valid_channel_cache_entry_impl(name, ent)
        {
            out.insert(name.to_string(), ent.clone());
        }
    }
    Ok(Value::Object(out))
}

// ---------------------------------------------------------------------------
// Ported `ch1-templates.cjs`, `js-tokenizer.cjs`, `js-serializer.cjs`
// ---------------------------------------------------------------------------

/// Port of `normalizeLangIdNode` (`src/compiler/ch1-templates.cjs:32`).
pub fn normalize_lang_id_node(raw_lang: Value, fallback: Value) -> Result<Value, String> {
    let fb = if crate::js::is_undefined(&fallback) {
        Value::String("en".to_string())
    } else {
        fallback
    };
    let Some(raw_s) = as_plain_string(&raw_lang) else {
        return Ok(fb);
    };
    let raw_lower = raw_s.trim().to_lowercase();
    let raw = raw_lower.replace('_', "-");
    if raw.is_empty() || raw == "auto" {
        return Ok(fb);
    }
    let matched = if raw == "en" || raw.starts_with("en-") || raw == "english" {
        "en"
    } else if raw == "ja" || raw.starts_with("ja-") || raw == "jp" || raw == "japanese" {
        "ja"
    } else if raw == "ko" || raw.starts_with("ko-") || raw == "kr" || raw == "korean" {
        "ko"
    } else if raw == "es" || raw.starts_with("es-") || raw == "spanish" {
        "es"
    } else if raw == "fr" || raw.starts_with("fr-") || raw == "french" {
        "fr"
    } else if raw == "de" || raw.starts_with("de-") || raw == "german" {
        "de"
    } else if raw == "tr"
        || raw.starts_with("tr-")
        || raw == "turkish"
        || raw == "türkçe"
        || raw == "turkce"
    {
        "tr"
    } else if raw == "yue"
        || raw.starts_with("yue-")
        || raw == "zh-yue"
        || raw.contains("cantonese")
    {
        "zh-CN"
    } else if matches!(
        raw.as_str(),
        "zh-tw" | "zh-hk" | "zh-mo" | "zh-hant" | "tw" | "hant"
    ) || raw.starts_with("zh-hk-")
        || raw.starts_with("zh-hant-")
    {
        "zh-TW"
    } else if raw == "zh" || raw == "zh-cn" || raw == "zh-hans" || raw.starts_with("zh-") {
        "zh-CN"
    } else {
        return Ok(fb);
    };
    Ok(Value::String(matched.to_string()))
}

fn is_id_char_code(c: u16) -> bool {
    (65..=90).contains(&c)
        || (97..=122).contains(&c)
        || (48..=57).contains(&c)
        || c == 95
        || c == 36
        || c > 127
}

fn check_is_id_char(val: &Value) -> Result<bool, String> {
    if !is_js_truthy(val) {
        return Ok(false);
    }
    let Some(units) = crate::js::string_units(val) else {
        return Err("TypeError: ch.charCodeAt is not a function".into());
    };
    Ok(units.first().is_some_and(|&c| is_id_char_code(c)))
}

/// Port of `isIdChar` (`src/compiler/js-tokenizer.cjs:60`).
pub fn is_id_char(ch: Value) -> Result<Value, String> {
    Ok(Value::Bool(check_is_id_char(&ch)?))
}

fn first_str_char(val: &Value) -> Option<char> {
    let units = crate::js::string_units(val)?;
    units.first().and_then(|&u| char::from_u32(u32::from(u)))
}

/// Port of `needsSpace` (`src/compiler/js-tokenizer.cjs:73`).
pub fn needs_space(a: Value, b: Value) -> Result<Value, String> {
    if !is_js_truthy(&a) || !is_js_truthy(&b) {
        return Ok(Value::Bool(false));
    }
    if check_is_id_char(&a)? && check_is_id_char(&b)? {
        return Ok(Value::Bool(true));
    }
    let ca = first_str_char(&a);
    let cb = first_str_char(&b);
    let res = matches!(
        (ca, cb),
        (Some('+'), Some('+'))
            | (Some('-'), Some('-'))
            | (Some('/'), Some('/'))
            | (Some('/'), Some('*'))
            | (Some('<'), Some('!'))
    );
    Ok(Value::Bool(res))
}

/// Port of `hasLoneUtf16Surrogate` (`src/compiler/js-serializer.cjs:147`).
pub fn has_lone_utf16_surrogate(str_val: Value) -> Result<Value, String> {
    if str_val.is_null() || crate::js::is_undefined(&str_val) {
        return Err("TypeError: Cannot read properties of null (reading 'length')".into());
    }
    let Some(units) = crate::js::string_units(&str_val) else {
        if let Some(arr) = str_val.as_array()
            && !arr.is_empty()
        {
            return Err("TypeError: strVal.charCodeAt is not a function".into());
        }
        return Ok(Value::Bool(false));
    };
    let mut k = 0;
    while k < units.len() {
        let cc = units[k];
        if (0xd800..=0xdbff).contains(&cc) {
            if let Some(&nx2) = units.get(k + 1)
                && (0xdc00..=0xdfff).contains(&nx2)
            {
                k += 2;
                continue;
            }
            return Ok(Value::Bool(true));
        }
        if (0xdc00..=0xdfff).contains(&cc) {
            return Ok(Value::Bool(true));
        }
        k += 1;
    }
    Ok(Value::Bool(false))
}

// ---------------------------------------------------------------------------
// Ported `glsl-minifier.cjs`
// ---------------------------------------------------------------------------

const GLSL_RESERVED_LIST: &str = "attribute const uniform varying buffer shared coherent volatile restrict readonly writeonly layout centroid flat smooth noperspective patch sample break continue do for while switch case default if else subroutine in out inout invariant discard return struct precision highp mediump lowp true false void main float double int uint bool vec2 vec3 vec4 dvec2 dvec3 dvec4 bvec2 bvec3 bvec4 ivec2 ivec3 ivec4 uvec2 uvec3 uvec4 mat2 mat3 mat4 mat2x2 mat2x3 mat2x4 mat3x2 mat3x3 mat3x4 mat4x2 mat4x3 mat4x4 dmat2 dmat3 dmat4 dmat2x2 dmat2x3 dmat2x4 dmat3x2 dmat3x3 dmat3x4 dmat4x2 dmat4x3 dmat4x4 sampler1D sampler2D sampler3D samplerCube sampler2DRect sampler1DShadow sampler2DShadow samplerCubeShadow sampler2DRectShadow sampler1DArray sampler2DArray sampler1DArrayShadow sampler2DArrayShadow samplerBuffer sampler2DMS sampler2DMSArray isampler1D isampler2D isampler3D isamplerCube isampler2DRect isampler1DArray isampler2DArray isamplerBuffer isampler2DMS isampler2DMSArray usampler1D usampler2D usampler3D usamplerCube usampler2DRect usampler1DArray usampler2DArray usamplerBuffer usampler2DMS usampler2DMSArray samplerCubeArray samplerCubeArrayShadow isamplerCubeArray usamplerCubeArray radians degrees sin cos tan asin acos atan sinh cosh tanh asinh acosh atanh pow exp log exp2 log2 sqrt inversesqrt abs sign floor trunc round roundEven ceil fract mod modf min max clamp mix step smoothstep isnan isinf floatBitsToInt floatBitsToUint intBitsToFloat uintBitsToFloat packSnorm2x16 unpackSnorm2x16 packUnorm2x16 unpackUnorm2x16 packHalf2x16 unpackHalf2x16 length distance dot cross normalize faceforward reflect refract matrixCompMult outerProduct transpose determinant inverse lessThan lessThanEqual greaterThan greaterThanEqual equal notEqual any all not textureSize texture textureProj textureLod textureOffset texelFetch texelFetchOffset textureProjOffset textureLodOffset textureProjLod textureProjLodOffset textureGrad textureGradOffset textureProjGrad textureProjGradOffset dFdx dFdy fwidth";

fn is_glsl_reserved(id: &str) -> bool {
    GLSL_RESERVED_LIST.split(' ').any(|w| w == id)
}

fn is_glsl_interface_qual(id: &str) -> bool {
    matches!(
        id,
        "uniform" | "in" | "out" | "varying" | "attribute" | "layout" | "buffer" | "shared"
    )
}

fn is_glsl_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn compact_glsl_line(line: &str) -> String {
    // 1. collapse whitespace runs to single ' '
    let mut s1 = String::with_capacity(line.len());
    let mut in_ws = false;
    for ch in line.chars() {
        if ch.is_whitespace() {
            if !in_ws {
                s1.push(' ');
                in_ws = true;
            }
        } else {
            in_ws = false;
            s1.push(ch);
        }
    }
    // 2. strip spaces around `{ } ( ) ; , = * / < > ? :`
    let ops = [
        '{', '}', '(', ')', ';', ',', '=', '*', '/', '<', '>', '?', ':',
    ];
    let chars: Vec<char> = s1.chars().collect();
    let mut s2 = String::with_capacity(s1.len());
    for (idx, &ch) in chars.iter().enumerate() {
        if ch == ' ' {
            let prev_op = idx > 0 && ops.contains(&chars[idx - 1]);
            let next_op = idx + 1 < chars.len() && ops.contains(&chars[idx + 1]);
            if prev_op || next_op {
                continue;
            }
        }
        s2.push(ch);
    }
    // 3. `\s*([+\-])\s*(?!\1)` & `([+\-])\s+(?![+\-])`
    let c2: Vec<char> = s2.chars().collect();
    let mut s3 = String::with_capacity(s2.len());
    let mut i = 0;
    while i < c2.len() {
        if c2[i].is_whitespace() {
            let mut j = i + 1;
            while j < c2.len() && c2[j].is_whitespace() {
                j += 1;
            }
            if j < c2.len() && matches!(c2[j], '+' | '-') {
                let op = c2[j];
                let mut k = j + 1;
                while k < c2.len() && c2[k].is_whitespace() {
                    k += 1;
                }
                if k >= c2.len() || c2[k] != op {
                    s3.push(op);
                    i = k;
                    continue;
                }
            }
            s3.push(c2[i]);
            i += 1;
        } else if matches!(c2[i], '+' | '-') {
            let op = c2[i];
            let mut k = i + 1;
            while k < c2.len() && c2[k].is_whitespace() {
                k += 1;
            }
            if k >= c2.len() || c2[k] != op {
                s3.push(op);
                i = k;
            } else {
                s3.push(op);
                i += 1;
            }
        } else {
            s3.push(c2[i]);
            i += 1;
        }
    }
    let s3b = {
        let c3: Vec<char> = s3.chars().collect();
        let mut out = String::with_capacity(s3.len());
        let mut idx = 0;
        while idx < c3.len() {
            if matches!(c3[idx], '+' | '-') && idx + 1 < c3.len() && c3[idx + 1].is_whitespace() {
                let mut k = idx + 1;
                while k < c3.len() && c3[k].is_whitespace() {
                    k += 1;
                }
                if k >= c3.len() || !matches!(c3[k], '+' | '-') {
                    out.push(c3[idx]);
                    idx = k;
                    continue;
                }
            }
            out.push(c3[idx]);
            idx += 1;
        }
        out
    };
    // 4-6: compact decimal literals:
    // (\d+\.\d*?[1-9])0+ -> $1 ; (\d+)\.0+ -> $1. ; 0(\.\d+) -> $1
    let bytes = s3b.as_bytes();
    let mut out = String::with_capacity(s3b.len());
    let mut p = 0;
    while p < bytes.len() {
        let prev_word_or_dot = p > 0 && (is_glsl_word_byte(bytes[p - 1]) || bytes[p - 1] == b'.');
        if !prev_word_or_dot && bytes[p].is_ascii_digit() {
            let start = p;
            while p < bytes.len() && bytes[p].is_ascii_digit() {
                p += 1;
            }
            if p < bytes.len() && bytes[p] == b'.' {
                let frac_start = p + 1;
                let mut frac_end = frac_start;
                while frac_end < bytes.len() && bytes[frac_end].is_ascii_digit() {
                    frac_end += 1;
                }
                let next_word_or_dot = frac_end < bytes.len()
                    && (is_glsl_word_byte(bytes[frac_end]) || bytes[frac_end] == b'.');
                if !next_word_or_dot && frac_end > frac_start {
                    let int_part = &s3b[start..p];
                    let frac_part = &s3b[frac_start..frac_end];
                    let trimmed_frac = frac_part.trim_end_matches('0');
                    if trimmed_frac.is_empty() {
                        out.push_str(int_part);
                        out.push('.');
                    } else if int_part == "0" {
                        out.push('.');
                        out.push_str(trimmed_frac);
                    } else {
                        out.push_str(int_part);
                        out.push('.');
                        out.push_str(trimmed_frac);
                    }
                    p = frac_end;
                    continue;
                }
                out.push_str(&s3b[start..frac_end]);
                p = frac_end;
                continue;
            }
            out.push_str(&s3b[start..p]);
            continue;
        }
        let ch = s3b[p..].chars().next().expect("valid utf8");
        out.push(ch);
        p += ch.len_utf8();
    }
    out
}

fn match_glsl_num_prefix(slice: &str) -> Option<usize> {
    let b = slice.as_bytes();
    if b.is_empty() {
        return None;
    }
    let mut i = 0;
    if b.len() >= 2 && b[0] == b'0' && matches!(b[1], b'x' | b'X') {
        i = 2;
        if i >= b.len() || !b[i].is_ascii_hexdigit() {
            return None;
        }
        while i < b.len() && b[i].is_ascii_hexdigit() {
            i += 1;
        }
    } else if b[0] == b'.' {
        i = 1;
        if i >= b.len() || !b[i].is_ascii_digit() {
            return None;
        }
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i < b.len() && matches!(b[i], b'e' | b'E') {
            let save = i;
            i += 1;
            if i < b.len() && matches!(b[i], b'+' | b'-') {
                i += 1;
            }
            let dstart = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            if i == dstart {
                i = save;
            }
        }
    } else if b[0].is_ascii_digit() {
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i < b.len() && b[i] == b'.' {
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
        if i < b.len() && matches!(b[i], b'e' | b'E') {
            let save = i;
            i += 1;
            if i < b.len() && matches!(b[i], b'+' | b'-') {
                i += 1;
            }
            let dstart = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            if i == dstart {
                i = save;
            }
        }
    } else {
        return None;
    }
    if i < b.len() && matches!(b[i], b'u' | b'U' | b'f' | b'F') {
        i += 1;
    }
    Some(i)
}

#[derive(Clone)]
enum GlslTok {
    Pre(String),
    Num(String),
    Id(String),
    Ch(String),
}

fn is_ws_tok(tok: &GlslTok) -> bool {
    matches!(tok, GlslTok::Ch(s) if s == " " || s == "\n")
}

/// Port of `minifyGlsl` (`src/compiler/glsl-minifier.cjs:29`).
pub fn minify_glsl(glsl: Value) -> Result<Value, String> {
    if glsl.is_null() || crate::js::is_undefined(&glsl) {
        return Err("TypeError: Cannot read properties of null (reading 'length')".into());
    }
    let items: Vec<String> = if let Some(s) = as_plain_string(&glsl) {
        s.encode_utf16()
            .map(|u| {
                char::from_u32(u32::from(u))
                    .unwrap_or('\u{FFFD}')
                    .to_string()
            })
            .collect()
    } else if let Some(arr) = glsl.as_array() {
        arr.iter().map(js_to_string).collect()
    } else {
        return Ok(Value::String(String::new()));
    };

    let mut no_comments = String::new();
    let mut i = 0;
    while i < items.len() {
        if items[i] == "/" && items.get(i + 1).is_some_and(|x| x == "/") {
            i += 2;
            while i < items.len() && items[i] != "\n" {
                i += 1;
            }
            continue;
        }
        if items[i] == "/" && items.get(i + 1).is_some_and(|x| x == "*") {
            i += 2;
            while i < items.len()
                && !(items[i] == "*" && items.get(i + 1).is_some_and(|x| x == "/"))
            {
                i += 1;
            }
            i += 2;
            no_comments.push(' ');
            continue;
        }
        no_comments.push_str(&items[i]);
        i += 1;
    }

    let mut res: Vec<String> = Vec::new();
    for raw_line in no_comments.split('\n') {
        let line = raw_line.trim_end_matches('\r').trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('#') {
            if res.last().is_some_and(|last| !last.ends_with('\n')) {
                res.push("\n".to_string());
            }
            res.push(format!("{line}\n"));
        } else {
            res.push(compact_glsl_line(line));
        }
    }
    let compact = res.concat().trim().to_string();
    if compact.is_empty() {
        return Ok(Value::String(compact));
    }

    let mut tokens: Vec<GlslTok> = Vec::new();
    let mut protected_ids: HashSet<String> = HashSet::new();
    let mut all_ids: HashSet<String> = HashSet::new();
    let bytes = compact.as_bytes();
    let mut pos = 0;
    while pos < compact.len() {
        let b = bytes[pos];
        if b == b'#' && (pos == 0 || bytes[pos - 1] == b'\n') {
            let mut j = pos + 1;
            while j < bytes.len() && bytes[j] != b'\n' {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'\n' {
                j += 1;
            }
            let pre = &compact[pos..j];
            tokens.push(GlslTok::Pre(pre.to_string()));
            let mut k = 0;
            let pb = pre.as_bytes();
            while k < pb.len() {
                if pb[k].is_ascii_alphabetic() || pb[k] == b'_' {
                    let s = k;
                    k += 1;
                    while k < pb.len() && is_glsl_word_byte(pb[k]) {
                        k += 1;
                    }
                    let id = pre[s..k].to_string();
                    protected_ids.insert(id.clone());
                    all_ids.insert(id);
                } else {
                    k += 1;
                }
            }
            pos = j;
            continue;
        }
        if (b.is_ascii_digit() || (b == b'.' && bytes.get(pos + 1).is_some_and(u8::is_ascii_digit)))
            && let Some(nlen) = match_glsl_num_prefix(&compact[pos..])
        {
            tokens.push(GlslTok::Num(compact[pos..pos + nlen].to_string()));
            pos += nlen;
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' {
            let mut j = pos + 1;
            while j < bytes.len() && is_glsl_word_byte(bytes[j]) {
                j += 1;
            }
            let id = compact[pos..j].to_string();
            all_ids.insert(id.clone());
            tokens.push(GlslTok::Id(id));
            pos = j;
            continue;
        }
        let Some(ch) = compact[pos..].chars().next() else {
            break;
        };
        tokens.push(GlslTok::Ch(ch.to_string()));
        pos += ch.len_utf8();
    }

    let mut brace_depth: i32 = 0;
    let mut paren_depth: i32 = 0;
    let mut stmt_ids: Vec<String> = Vec::new();
    let mut stmt_has_interface = false;
    let mut struct_pending = false;
    let mut protected_block_depth: i32 = -1;
    let mut prev_sig: Option<&GlslTok> = None;
    let mut top_level_fn_names: HashSet<String> = HashSet::new();
    let mut local_non_call_ids: HashSet<String> = HashSet::new();

    for idx in 0..tokens.len() {
        let tk = &tokens[idx];
        if matches!(tk, GlslTok::Pre(_)) || is_ws_tok(tk) {
            continue;
        }
        let next_sig = tokens[idx + 1..]
            .iter()
            .find(|ntk| !matches!(ntk, GlslTok::Pre(_)) && !is_ws_tok(ntk));

        match tk {
            GlslTok::Id(v) => {
                let is_dot_member = matches!(prev_sig, Some(GlslTok::Ch(c)) if c == ".");
                if is_dot_member
                    || is_glsl_reserved(v)
                    || v.starts_with("gl_")
                    || v.starts_with("__")
                    || protected_block_depth >= 0
                    || struct_pending
                {
                    protected_ids.insert(v.clone());
                }
                if v == "struct" {
                    struct_pending = true;
                }
                if brace_depth == 0 {
                    if paren_depth == 0 && is_glsl_interface_qual(v) {
                        stmt_has_interface = true;
                    }
                    if paren_depth == 0
                        && matches!(prev_sig, Some(GlslTok::Id(_)))
                        && matches!(next_sig, Some(GlslTok::Ch(c)) if c == "(")
                        && !is_glsl_reserved(v)
                    {
                        top_level_fn_names.insert(v.clone());
                    }
                    stmt_ids.push(v.clone());
                } else if !is_dot_member
                    && !matches!(next_sig, Some(GlslTok::Ch(c)) if c == "(")
                    && !is_glsl_reserved(v)
                {
                    local_non_call_ids.insert(v.clone());
                }
            }
            GlslTok::Ch(v) => match v.as_str() {
                "{" => {
                    if stmt_has_interface || struct_pending {
                        for sid in &stmt_ids {
                            protected_ids.insert(sid.clone());
                        }
                        if protected_block_depth < 0 {
                            protected_block_depth = brace_depth;
                        }
                    }
                    brace_depth += 1;
                    if brace_depth == 1 {
                        stmt_ids.clear();
                        stmt_has_interface = false;
                    }
                }
                "}" => {
                    brace_depth = (brace_depth - 1).max(0);
                    if brace_depth == 0 && paren_depth == 0 && protected_block_depth < 0 {
                        stmt_ids.clear();
                        stmt_has_interface = false;
                    }
                }
                "(" => paren_depth += 1,
                ")" => paren_depth = (paren_depth - 1).max(0),
                ";" => {
                    if brace_depth == 0 && paren_depth == 0 {
                        if stmt_has_interface {
                            for sid in &stmt_ids {
                                protected_ids.insert(sid.clone());
                            }
                        }
                        stmt_ids.clear();
                        stmt_has_interface = false;
                    }
                    if protected_block_depth >= 0 && brace_depth == protected_block_depth {
                        protected_block_depth = -1;
                        struct_pending = false;
                    } else if struct_pending && protected_block_depth < 0 {
                        struct_pending = false;
                    }
                }
                _ => {}
            },
            GlslTok::Pre(_) | GlslTok::Num(_) => {}
        }
        prev_sig = Some(tk);
    }

    for fn_name in &top_level_fn_names {
        if local_non_call_ids.contains(fn_name) {
            protected_ids.insert(fn_name.clone());
        }
    }

    let mut counts: HashMap<&str, usize> = HashMap::new();
    prev_sig = None;
    for tk in &tokens {
        if matches!(tk, GlslTok::Pre(_)) || is_ws_tok(tk) {
            continue;
        }
        if let GlslTok::Id(v) = tk
            && !matches!(prev_sig, Some(GlslTok::Ch(c)) if c == ".")
            && !protected_ids.contains(v.as_str())
            && v.len() >= 2
        {
            *counts.entry(v.as_str()).or_insert(0) += 1;
        }
        prev_sig = Some(tk);
    }

    let mut candidates: Vec<(&str, usize)> = counts.into_iter().collect();
    candidates.sort_by(|a, b| {
        let save_a = (a.0.len() - 1) * a.1;
        let save_b = (b.0.len() - 1) * b.1;
        save_b.cmp(&save_a).then_with(|| a.0.cmp(b.0))
    });

    const SHORT_FIRST: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const SHORT_REST: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut used_names: HashSet<String> = protected_ids.union(&all_ids).cloned().collect();
    let mut rename_map: HashMap<&str, String> = HashMap::new();
    let mut seq_idx: usize = 0;

    for (orig, _) in candidates {
        let cand = loop {
            let c_len = SHORT_FIRST.len();
            let r_len = SHORT_REST.len();
            let candidate = if seq_idx < c_len {
                (SHORT_FIRST[seq_idx] as char).to_string()
            } else {
                let rem = seq_idx - c_len;
                let first = SHORT_FIRST[(rem / r_len) % c_len] as char;
                let second = SHORT_REST[rem % r_len] as char;
                if rem < c_len * r_len {
                    format!("{first}{second}")
                } else {
                    format!("{first}{second}{}", rem / (c_len * r_len))
                }
            };
            seq_idx += 1;
            if !used_names.contains(&candidate)
                && !is_glsl_reserved(&candidate)
                && !candidate.starts_with("gl_")
                && !candidate.starts_with("__")
            {
                used_names.insert(candidate.clone());
                break candidate;
            }
        };
        if cand.len() < orig.len() {
            rename_map.insert(orig, cand);
        }
    }

    if rename_map.is_empty() {
        return Ok(Value::String(compact));
    }

    let mut out = String::with_capacity(compact.len());
    prev_sig = None;
    for tk in &tokens {
        if let GlslTok::Pre(s) = tk {
            out.push_str(s);
            continue;
        }
        if is_ws_tok(tk) {
            if let GlslTok::Ch(s) = tk {
                out.push_str(s);
            }
            continue;
        }
        match tk {
            GlslTok::Id(v) => {
                if !matches!(prev_sig, Some(GlslTok::Ch(c)) if c == ".")
                    && let Some(renamed) = rename_map.get(v.as_str())
                {
                    out.push_str(renamed);
                } else {
                    out.push_str(v);
                }
            }
            GlslTok::Num(s) | GlslTok::Ch(s) => out.push_str(s),
            GlslTok::Pre(_) => {}
        }
        prev_sig = Some(tk);
    }

    Ok(Value::String(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_channel_and_base_cache() {
        assert_eq!(
            resolve_channel_shard_filename(json!("periodicPicker2d")).unwrap(),
            json!("ch-periodicPicker-2d.json")
        );
        assert_eq!(
            resolve_channel_cache_format(json!("omni")).unwrap(),
            json!("minCode")
        );
        assert_eq!(
            normalize_lang_id_node(json!("zh_HK"), json!("en")).unwrap(),
            json!("zh-TW")
        );
    }

    #[test]
    fn minifies_glsl_and_checks_tokens() {
        assert_eq!(
            minify_glsl(json!(
                "void main(){ float longVarName = 1.000; gl_FragColor = vec4(longVarName); }"
            ))
            .unwrap(),
            json!("void main(){float a=1.;gl_FragColor=vec4(a);}")
        );
        assert_eq!(needs_space(json!("a"), json!("b")).unwrap(), json!(true));
        assert_eq!(needs_space(json!("+"), json!("b")).unwrap(), json!(false));
        assert_eq!(
            has_lone_utf16_surrogate(json!({ "$utf16": [0xd800] })).unwrap(),
            json!(true)
        );
    }
}
