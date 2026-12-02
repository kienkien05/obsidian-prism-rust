//! The Rust port of `src/platform/` (pure shortcut/process/manifest/registry helpers).

#![forbid(unsafe_code)]

use serde_json::{Value, json};
use std::collections::HashSet;

const CDP_OPT_IN_SWITCH: &str = "--remote-debugging-port=0";
const PROTECTED_USER_PATHS: &[&str] = &[
    "config.json",
    "project-partitions.json",
    "custom.css",
    ".bundle-cache.json",
    ".bundle-cache/",
    ".daemon.pid",
    ".watch.pid",
    ".relaunch-prompt-state.json",
    ".pending-restore-run-in-bg.json",
    "repo-meta.json",
    "wallpapers/",
    "backups/",
];

// ---------------------------------------------------------------------------
// Shared JS helpers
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
        Value::Number(n) => n.to_string(),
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

fn js_number_val(val: &Value) -> f64 {
    if crate::js::is_undefined(val) {
        return f64::NAN;
    }
    match val {
        Value::Null => 0.0,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        Value::Array(arr) => {
            if arr.is_empty() {
                0.0
            } else if arr.len() == 1 {
                js_number_val(&arr[0])
            } else {
                f64::NAN
            }
        }
        Value::Object(map) => {
            if map.len() == 1
                && let Some(Value::String(tag)) = map.get("$num")
            {
                return match tag.as_str() {
                    "-0" => -0.0,
                    "Infinity" => f64::INFINITY,
                    "-Infinity" => f64::NEG_INFINITY,
                    _ => f64::NAN,
                };
            }
            f64::NAN
        }
    }
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn contains_ci_word(haystack: &str, needle: &[u8]) -> bool {
    let bytes = haystack.as_bytes();
    if bytes.len() < needle.len() {
        return false;
    }
    for i in 0..=bytes.len() - needle.len() {
        if bytes[i..i + needle.len()].eq_ignore_ascii_case(needle) {
            let before_ok = i == 0 || !is_word_byte(bytes[i - 1]);
            let after_idx = i + needle.len();
            let after_ok = after_idx == bytes.len() || !is_word_byte(bytes[after_idx]);
            if before_ok && after_ok {
                return true;
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Ported `host-relaunch.cjs`
// ---------------------------------------------------------------------------

fn win_basename(s: &str) -> &str {
    let trimmed = s.trim_end_matches(['\\', '/']);
    let idx = trimmed.rfind(['\\', '/']).map_or(0, |i| i + 1);
    &trimmed[idx..]
}

fn matches_antigravity_app_helper(s: &str) -> bool {
    let low = s.to_ascii_lowercase();
    let needle = "antigravity";
    let mut from = 0;
    while let Some(pos) = low[from..].find(needle) {
        let mut idx = from + pos + needle.len();
        // optional ` helper` + optional ` (...)`
        if low[idx..].starts_with(" ") {
            let rest = low[idx..].trim_start();
            if let Some(after_helper) = rest.strip_prefix("helper") {
                idx = low.len() - after_helper.len();
                let rest2 = low[idx..].trim_start();
                if rest2.starts_with('(')
                    && let Some(close) = rest2.find(')')
                    && close > 1
                {
                    idx = low.len() - rest2[close + 1..].len();
                }
            }
        }
        let tail = &low[idx..];
        if tail.starts_with(".app/contents/macos/") || tail.starts_with(".app\\contents\\macos\\") {
            return true;
        }
        from += pos + 1;
    }
    false
}

/// Port of `isElectronHostBinaryPath` (`src/platform/host-relaunch.cjs:22`).
pub fn is_electron_host_binary_path(raw_path: Value) -> Result<Value, String> {
    let s = js_or_empty_string(&raw_path).trim().to_string();
    if s.is_empty() {
        return Ok(Value::Bool(false));
    }
    let base = win_basename(&s).to_ascii_lowercase();
    if matches!(
        base.as_str(),
        "antigravity" | "antigravity.exe" | "agy" | "agy.exe"
    ) {
        return Ok(Value::Bool(true));
    }
    Ok(Value::Bool(matches_antigravity_app_helper(&s)))
}

/// Port of `normalizeLoopbackPort` (`src/platform/host-relaunch.cjs:65`).
pub fn normalize_loopback_port(raw_port: Value) -> Result<Value, String> {
    let n = js_number_val(&raw_port);
    if n.is_finite() && n.fract() == 0.0 && (1.0..=65535.0).contains(&n) {
        return Ok(json!(n as i64));
    }
    Ok(json!(0))
}

/// Port of `isAntigravityCdpVersionInfo` (`src/platform/host-relaunch.cjs:83`).
pub fn is_antigravity_cdp_version_info(info: Value, port: Value) -> Result<Value, String> {
    let Some(map) = info.as_object() else {
        return Ok(Value::Bool(false));
    };
    let browser = map
        .get("Browser")
        .map(js_or_empty_string)
        .unwrap_or_default();
    let ua = map
        .get("User-Agent")
        .map(js_or_empty_string)
        .unwrap_or_default();
    let sig = format!("{browser} {ua}");
    if contains_ci_word(&sig, b"edg")
        && sig.to_ascii_lowercase().contains("edg/")
        && !contains_ci_word(&sig, b"antigravity")
    {
        return Ok(Value::Bool(false));
    }
    let Some(ws_raw) = map.get("webSocketDebuggerUrl").and_then(as_plain_string) else {
        return Ok(Value::Bool(false));
    };
    let ws_url = ws_raw.trim();
    if ws_url.is_empty() {
        return Ok(Value::Bool(false));
    }
    let low = ws_url.to_ascii_lowercase();
    let Some(rest) = low.strip_prefix("ws://") else {
        return Ok(Value::Bool(false));
    };
    let (authority, path_part) = match rest.find(['/', '?', '#']) {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    if !path_part.starts_with("/devtools/browser/") {
        return Ok(Value::Bool(false));
    }
    let (host, port_opt) = if let Some(after_bracket) = authority.strip_prefix("[::1]") {
        if after_bracket.is_empty() {
            ("[::1]", None)
        } else if let Some(pstr) = after_bracket.strip_prefix(':') {
            ("[::1]", Some(pstr))
        } else {
            return Ok(Value::Bool(false));
        }
    } else if let Some((h, pstr)) = authority.split_once(':') {
        (h, Some(pstr))
    } else {
        (authority, None)
    };
    if !matches!(host, "127.0.0.1" | "localhost" | "[::1]") {
        return Ok(Value::Bool(false));
    }
    let port_num: f64 = match port_opt {
        Some(s) if !s.is_empty() => match s.parse::<u16>() {
            Ok(p) => f64::from(p),
            Err(_) => return Ok(Value::Bool(false)),
        },
        Some(_) => 80.0,
        None => 80.0,
    };
    let expected = js_number_val(&port);
    Ok(Value::Bool(expected.is_finite() && port_num == expected))
}

// ---------------------------------------------------------------------------
// Ported `install-manifest.cjs`
// ---------------------------------------------------------------------------

fn is_safe_managed_rel_path_str(s: &str) -> bool {
    if s.is_empty() || s.trim() != s || s.contains(['\0', '\r', '\n']) {
        return false;
    }
    let unified = s.replace('\\', "/");
    if unified.starts_with('/') || unified.ends_with('/') || unified.contains(':') {
        return false;
    }
    for seg in unified.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            return false;
        }
    }
    true
}

fn normalize_protected_rule(raw: &Value) -> Option<(String, String)> {
    let s = as_plain_string(raw)?;
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    let unified = trimmed.replace('\\', "/");
    let no_dot = unified.strip_prefix("./").unwrap_or(&unified);
    let is_dir = no_dot.ends_with('/');
    let core = no_dot.trim_end_matches('/');
    if core.is_empty() || !is_safe_managed_rel_path_str(core) {
        return None;
    }
    let canonical = if is_dir {
        format!("{core}/")
    } else {
        core.to_string()
    };
    Some((canonical, core.to_ascii_lowercase()))
}

fn collect_rules_list(arg: &Value) -> Vec<(String, String)> {
    let mut rules = Vec::new();
    if let Some(arr) = arg.as_array() {
        for item in arr {
            if let Some(r) = normalize_protected_rule(item) {
                rules.push(r);
            }
        }
    } else {
        for &p in PROTECTED_USER_PATHS {
            if let Some(r) = normalize_protected_rule(&Value::String(p.to_string())) {
                rules.push(r);
            }
        }
    }
    rules
}

fn is_protected_user_path_with_rules(rel_path: &Value, rules: &[(String, String)]) -> bool {
    let Some(s) = as_plain_string(rel_path) else {
        return false;
    };
    let t = s.trim();
    if t.is_empty() {
        return false;
    }
    let unified = t.replace('\\', "/");
    let no_dot = unified.strip_prefix("./").unwrap_or(&unified);
    let clean = no_dot.trim_end_matches('/');
    if clean.is_empty() {
        return false;
    }
    let lower = clean.to_ascii_lowercase();
    for (_, r_low) in rules {
        if lower == *r_low || lower.starts_with(&format!("{r_low}/")) {
            return true;
        }
    }
    false
}

/// Port of `isProtectedUserPath` (`src/platform/install-manifest.cjs:77`).
pub fn is_protected_user_path(rel_path: Value, protected_paths: Value) -> Result<Value, String> {
    let rules = collect_rules_list(&protected_paths);
    Ok(Value::Bool(is_protected_user_path_with_rules(
        &rel_path, &rules,
    )))
}

fn merge_protected_rules(extra: &Value) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for &p in PROTECTED_USER_PATHS {
        if let Some((canon, low)) = normalize_protected_rule(&Value::String(p.to_string()))
            && seen.insert(low.clone())
        {
            out.push((canon, low));
        }
    }
    if let Some(arr) = extra.as_array() {
        for item in arr {
            if let Some((canon, low)) = normalize_protected_rule(item)
                && seen.insert(low.clone())
            {
                out.push((canon, low));
            }
        }
    }
    out
}

/// Port of `mergeProtectedUserPaths` (`src/platform/install-manifest.cjs:90`).
pub fn merge_protected_user_paths(extra_protected_paths: Value) -> Result<Value, String> {
    let merged = merge_protected_rules(&extra_protected_paths);
    Ok(Value::Array(
        merged
            .into_iter()
            .map(|(canon, _)| Value::String(canon))
            .collect(),
    ))
}

/// Port of `classifyObsoleteCandidate` (`src/platform/install-manifest.cjs:102`).
pub fn classify_obsolete_candidate(
    rel_path: Value,
    protected_paths: Value,
) -> Result<Value, String> {
    let Some(s) = as_plain_string(&rel_path) else {
        return Ok(json!({ "allowed": false, "reason": "unsafe_path" }));
    };
    if !is_safe_managed_rel_path_str(&s) {
        return Ok(json!({ "allowed": false, "reason": "unsafe_path" }));
    }
    let rules = if protected_paths.is_array() {
        merge_protected_rules(&protected_paths)
    } else {
        merge_protected_rules(&Value::Array(
            PROTECTED_USER_PATHS
                .iter()
                .map(|p| Value::String((*p).to_string()))
                .collect(),
        ))
    };
    if is_protected_user_path_with_rules(&rel_path, &rules) {
        return Ok(json!({ "allowed": false, "reason": "protected_user_path" }));
    }
    Ok(json!({ "allowed": true, "reason": "ok", "normalizedPath": s.replace('\\', "/") }))
}

// ---------------------------------------------------------------------------
// Ported `process-probe.cjs`
// ---------------------------------------------------------------------------

/// Port of `matchesExpectedDaemonSignature` (`src/platform/process-probe.cjs:86`).
pub fn matches_expected_daemon_signature(
    image_name: Value,
    command_line: Value,
    opts: Value,
) -> Result<Value, String> {
    let img = js_or_empty_string(&image_name).trim().to_ascii_lowercase();
    let cmd = js_or_empty_string(&command_line)
        .replace('\\', "/")
        .to_ascii_lowercase();
    if img.is_empty() {
        return Ok(Value::Bool(false));
    }
    if !cmd.is_empty() && cmd.contains("--type=") {
        return Ok(Value::Bool(false));
    }
    let opts_obj = opts.as_object();
    let matched_lock_pid = opts_obj
        .and_then(|o| o.get("matchedLockPid"))
        .is_some_and(is_js_truthy);
    let lock_started_at = opts_obj
        .and_then(|o| o.get("lockStartedAt"))
        .map(js_number_val)
        .filter(|n| n.is_finite() && *n > 0.0)
        .unwrap_or(0.0);
    let proc_start_ms = opts_obj
        .and_then(|o| o.get("processStartMs"))
        .map(js_number_val)
        .filter(|n| n.is_finite() && *n > 0.0)
        .unwrap_or(0.0);
    if lock_started_at > 0.0
        && proc_start_ms > 0.0
        && (proc_start_ms > lock_started_at + 5000.0 || lock_started_at - proc_start_ms > 120000.0)
    {
        return Ok(Value::Bool(false));
    }
    for kw in [
        "node",
        "nodejs",
        "obsidian-prism",
        "watcher",
        "agy-claude-style",
    ] {
        let exe = format!("{kw}.exe");
        if contains_ci_word(&img, exe.as_bytes()) || contains_ci_word(&img, kw.as_bytes()) {
            return Ok(Value::Bool(true));
        }
    }
    let has_host_img = ["antigravity", "electron", "agy"]
        .iter()
        .any(|kw| contains_ci_word(&img, kw.as_bytes()) || img.contains(&format!("{kw}.exe")));
    if has_host_img {
        if cmd.is_empty() {
            return Ok(Value::Bool(false));
        }
        let has_prism_owner = cmd.contains("obsidian-prism")
            || cmd.contains("antigravity-prism")
            || cmd.contains("agy-claude-style");
        let has_daemon_entry = ["sidecars/daemon/main.mjs", "/daemon/main.mjs", "/watch.js"]
            .iter()
            .any(|p| {
                if let Some(idx) = cmd.find(p) {
                    let after = idx + p.len();
                    after == cmd.len() || !is_word_byte(cmd.as_bytes()[after])
                } else {
                    false
                }
            });
        if has_prism_owner && has_daemon_entry {
            return Ok(Value::Bool(true));
        }
        let has_loader = cmd
            .find("sidecar_sdk/register_loader.js")
            .is_some_and(|idx| {
                let after = idx + "sidecar_sdk/register_loader.js".len();
                after == cmd.len() || !is_word_byte(cmd.as_bytes()[after])
            });
        if matched_lock_pid && has_loader {
            let mut from = 0;
            while let Some(pos) = cmd[from..].find("main.mjs") {
                let abs = from + pos;
                let before_ok = abs == 0
                    || cmd.as_bytes()[abs - 1].is_ascii_whitespace()
                    || cmd.as_bytes()[abs - 1] == b'/';
                let after = abs + 8;
                let after_ok = after == cmd.len()
                    || cmd.as_bytes()[after].is_ascii_whitespace()
                    || matches!(cmd.as_bytes()[after], b'"' | b'\'');
                if before_ok && after_ok {
                    return Ok(Value::Bool(true));
                }
                from = abs + 1;
            }
        }
        return Ok(Value::Bool(false));
    }
    Ok(Value::Bool(false))
}

/// Port of `parseWindowsTasklistCsv` (`src/platform/process-probe.cjs:120`).
pub fn parse_windows_tasklist_csv(csv_text: Value) -> Result<Value, String> {
    let raw = js_or_empty_string(&csv_text);
    let mut rows = Vec::new();
    for raw_line in raw.split('\n') {
        let line = raw_line.trim_end_matches('\r').trim();
        if line.is_empty() || !line.starts_with('"') {
            continue;
        }
        let chars: Vec<char> = line.chars().collect();
        let mut cols: Vec<String> = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '"' {
                i += 1;
                let mut val = String::new();
                while i < chars.len() {
                    if chars[i] == '"' {
                        if i + 1 < chars.len() && chars[i + 1] == '"' {
                            val.push('"');
                            i += 2;
                            continue;
                        }
                        i += 1;
                        break;
                    }
                    val.push(chars[i]);
                    i += 1;
                }
                cols.push(val);
                while i < chars.len() && chars[i] != ',' {
                    i += 1;
                }
                if i < chars.len() && chars[i] == ',' {
                    i += 1;
                }
            } else {
                let mut comma = None;
                for (offset, &ch) in chars[i..].iter().enumerate() {
                    if ch == ',' {
                        comma = Some(i + offset);
                        break;
                    }
                }
                match comma {
                    None => {
                        let rest: String = chars[i..].iter().collect();
                        cols.push(rest.trim().to_string());
                        break;
                    }
                    Some(cidx) => {
                        let slice: String = chars[i..cidx].iter().collect();
                        cols.push(slice.trim().to_string());
                        i = cidx + 1;
                    }
                }
            }
        }
        if cols.len() < 2 {
            continue;
        }
        let Ok(pid) = cols[1].trim().parse::<i64>() else {
            continue;
        };
        if pid <= 0 {
            continue;
        }
        rows.push(json!({
            "imageName": cols[0].trim(),
            "pid": pid,
            "sessionName": cols.get(2).map_or("", String::as_str),
            "memUsage": cols.get(4).map_or("", String::as_str),
            "status": cols.get(5).map_or("", String::as_str),
            "windowTitle": if cols.len() >= 9 { cols[8].trim() } else { "" },
        }));
    }
    Ok(Value::Array(rows))
}

// ---------------------------------------------------------------------------
// Ported `relaunch-helper.cjs`
// ---------------------------------------------------------------------------

/// Port of `normalizeMacAppBundlePath` (`src/platform/relaunch-helper.cjs:225`).
pub fn normalize_mac_app_bundle_path(raw_path: Value) -> Result<Value, String> {
    let s = js_or_empty_string(&raw_path).trim().to_string();
    if s.is_empty() {
        return Ok(Value::String("/Applications/Antigravity.app".to_string()));
    }
    let low = s.to_ascii_lowercase();
    if let Some(pos) = low.find(".app") {
        let end = pos + 4;
        if end == s.len() || s.as_bytes()[end] == b'/' {
            return Ok(Value::String(s[..end].to_string()));
        }
    }
    Ok(Value::String("/Applications/Antigravity.app".to_string()))
}

// ---------------------------------------------------------------------------
// Ported `shortcut-flags.cjs`
// ---------------------------------------------------------------------------

fn has_remote_debugging_port_switch_str(raw: &str) -> bool {
    if raw.is_empty() {
        return false;
    }
    let low = raw.to_lowercase();
    let needle = "--remote-debugging-port";
    let bytes = low.as_bytes();
    let mut from = 0;
    while from + needle.len() <= bytes.len() {
        let Some(pos) = low[from..].find(needle) else {
            return false;
        };
        let idx = from + pos;
        let prev = if idx == 0 { b' ' } else { bytes[idx - 1] };
        let after_idx = idx + needle.len();
        let next = if after_idx >= bytes.len() {
            b' '
        } else {
            bytes[after_idx]
        };
        let prev_ok = matches!(prev, b' ' | b'\t' | b'"' | b'\'');
        let next_ok = matches!(next, b'=' | b' ' | b'\t' | b'"' | b'\'');
        if prev_ok && next_ok {
            return true;
        }
        from = idx + needle.len();
    }
    false
}

/// Port of `hasRemoteDebuggingPortSwitch` (`src/platform/shortcut-flags.cjs:12`).
pub fn has_remote_debugging_port_switch(command_line: Value) -> Result<Value, String> {
    let raw = js_or_empty_string(&command_line);
    Ok(Value::Bool(has_remote_debugging_port_switch_str(&raw)))
}

/// Port of `appendCdpFlagToArguments` (`src/platform/shortcut-flags.cjs:33`).
pub fn append_cdp_flag_to_arguments(raw_args: Value) -> Result<Value, String> {
    let orig = js_or_empty_string(&raw_args);
    if has_remote_debugging_port_switch_str(&orig) {
        return Ok(json!({ "args": orig, "changed": false }));
    }
    let trimmed = orig.trim();
    if trimmed.is_empty() {
        return Ok(json!({ "args": CDP_OPT_IN_SWITCH, "changed": true }));
    }
    Ok(json!({
        "args": format!("{trimmed} {CDP_OPT_IN_SWITCH}"),
        "changed": true
    }))
}

/// Port of `stripCdpFlagFromArguments` (`src/platform/shortcut-flags.cjs:46`).
pub fn strip_cdp_flag_from_arguments(raw_args: Value) -> Result<Value, String> {
    let s = js_or_empty_string(&raw_args);
    if s.is_empty() {
        return Ok(json!({ "args": "", "changed": false }));
    }
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    let mut tokens: Vec<String> = Vec::new();
    let mut i = 0;
    let mut removed = false;
    while i < len {
        while i < len && matches!(chars[i], ' ' | '\t' | '\r' | '\n') {
            i += 1;
        }
        if i >= len {
            break;
        }
        let start = i;
        let mut in_quote: Option<char> = None;
        while i < len {
            let ch = chars[i];
            if let Some(q) = in_quote {
                if ch == '\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if ch == q {
                    in_quote = None;
                }
                i += 1;
            } else {
                if matches!(ch, ' ' | '\t' | '\r' | '\n') {
                    break;
                }
                if ch == '"' || ch == '\'' {
                    in_quote = Some(ch);
                }
                i += 1;
            }
        }
        let tok: String = chars[start..i].iter().collect();
        let unquoted = if (tok.starts_with('"') && tok.ends_with('"') && tok.len() >= 2)
            || (tok.starts_with('\'') && tok.ends_with('\'') && tok.len() >= 2)
        {
            &tok[1..tok.len() - 1]
        } else {
            tok.as_str()
        };
        if unquoted.eq_ignore_ascii_case(CDP_OPT_IN_SWITCH) {
            removed = true;
        } else {
            tokens.push(tok);
        }
    }
    if !removed {
        return Ok(json!({ "args": s, "changed": false }));
    }
    Ok(json!({ "args": tokens.join(" "), "changed": true }))
}

/// Port of `isAntigravityShortcutTarget` (`src/platform/shortcut-flags.cjs:89`).
pub fn is_antigravity_shortcut_target(target_path: Value) -> Result<Value, String> {
    let raw = js_or_empty_string(&target_path);
    let cleaned = raw.trim().trim_matches('"');
    if cleaned.is_empty() {
        return Ok(Value::Bool(false));
    }
    let base = cleaned
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    Ok(Value::Bool(base == "antigravity.exe"))
}

fn is_appimage_antigravity_base(base: &str) -> bool {
    let Some(stem) = base.strip_suffix(".appimage") else {
        return false;
    };
    if stem == "antigravity" {
        return true;
    }
    let Some(rest) = stem.strip_prefix("antigravity") else {
        return false;
    };
    rest.len() >= 2
        && matches!(rest.as_bytes()[0], b'-' | b'_' | b'.')
        && rest[1..]
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-'))
}

/// Port of `isAntigravityLinuxTarget` (`src/platform/shortcut-flags.cjs:98`).
pub fn is_antigravity_linux_target(target_path: Value) -> Result<Value, String> {
    let raw = js_or_empty_string(&target_path);
    let cleaned = raw.trim().trim_matches(['"', '\'']);
    if cleaned.is_empty() {
        return Ok(Value::Bool(false));
    }
    let low = cleaned.replace('\\', "/").to_lowercase();
    for bad in [
        "antigravity-tools",
        "antigravity_tools",
        "uninstall",
        "obsidian-prism",
        "chrome_crashpad_handler",
        "language_server",
    ] {
        if low.contains(bad) {
            return Ok(Value::Bool(false));
        }
    }
    let base = low.rsplit('/').next().unwrap_or("").trim();
    if base.is_empty() {
        return Ok(Value::Bool(false));
    }
    Ok(Value::Bool(
        base == "antigravity" || is_appimage_antigravity_base(base),
    ))
}

/// Port of `isMainAntigravityProcessSignature` (`src/platform/shortcut-flags.cjs:121`).
pub fn is_main_antigravity_process_signature(
    image_name: Value,
    command_line: Value,
) -> Result<Value, String> {
    let raw_img = js_or_empty_string(&image_name);
    let trimmed_img = raw_img.trim().trim_matches(['"', '\'']);
    let norm_img = trimmed_img.replace('\\', "/").to_lowercase();
    for bad in [
        "antigravity-tools",
        "antigravity_tools",
        "uninstall",
        "chrome_crashpad_handler",
        "language_server",
    ] {
        if norm_img.contains(bad) {
            return Ok(Value::Bool(false));
        }
    }
    let base_img = norm_img.rsplit('/').next().unwrap_or("").trim();
    let valid_base = base_img == "antigravity"
        || base_img == "antigravity.exe"
        || is_appimage_antigravity_base(base_img);
    if !valid_base {
        return Ok(Value::Bool(false));
    }
    let norm_cmd = js_or_empty_string(&command_line)
        .replace('\\', "/")
        .to_lowercase();
    if norm_cmd.is_empty() {
        return Ok(Value::Bool(true));
    }
    if norm_cmd.contains("--type=") {
        return Ok(Value::Bool(false));
    }
    for bad in [
        "chrome_crashpad_handler",
        "language_server",
        "sidecar_sdk",
        "register_loader.js",
        "sidecars/daemon/main.mjs",
        "/daemon/main.mjs",
        "/watch.js",
        "--run-guard",
        "antigravity-tools",
        "antigravity_tools",
        "uninstall antigravity",
    ] {
        if norm_cmd.contains(bad) {
            return Ok(Value::Bool(false));
        }
    }
    Ok(Value::Bool(true))
}

// ---------------------------------------------------------------------------
// Ported `win-lnk.cjs`
// ---------------------------------------------------------------------------

/// Port of `parseRegQueryValue` (`src/platform/win-lnk.cjs:438`).
pub fn parse_reg_query_value(output: Value, value_name: Value) -> Result<Value, String> {
    let expected = js_or_empty_string(&value_name).trim().to_lowercase();
    let raw = js_or_empty_string(&output);
    for raw_line in raw.split('\n') {
        let line = raw_line.trim_end_matches('\r').trim();
        if line.is_empty() {
            continue;
        }
        // Match `<name>  REG_SZ|REG_EXPAND_SZ  <value>` (case-insensitive tag)
        let mut matched = None;
        for tag in ["REG_EXPAND_SZ", "REG_SZ"] {
            let low_line = line.to_ascii_lowercase();
            let low_tag = tag.to_ascii_lowercase();
            if let Some(pos) = low_line.find(&low_tag) {
                let before = &line[..pos];
                let after = &line[pos + tag.len()..];
                if !before.trim().is_empty()
                    && before.chars().last().is_some_and(char::is_whitespace)
                    && after.chars().next().is_some_and(char::is_whitespace)
                    && !after.trim().is_empty()
                {
                    matched = Some((before.trim(), after.trim()));
                    break;
                }
            }
        }
        let Some((name_part, val_part)) = matched else {
            continue;
        };
        if !expected.is_empty() && name_part.to_lowercase() != expected {
            continue;
        }
        return Ok(Value::String(val_part.to_string()));
    }
    Ok(Value::String(String::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tasklist_and_daemon_sig() {
        let csv = "\"Antigravity.exe\",\"1234\",\"Console\",\"1\",\"100,000 K\",\"Running\",\"DESKTOP\\User\",\"0:00:05\",\"Obsidian Prism\"";
        let parsed = parse_windows_tasklist_csv(json!(csv)).unwrap();
        let arr = parsed.as_array().unwrap();
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0]["pid"], json!(1234));
        assert_eq!(
            matches_expected_daemon_signature(
                json!("Antigravity.exe"),
                json!("C:\\app\\obsidian-prism\\sidecars\\daemon\\main.mjs"),
                json!(null)
            )
            .unwrap(),
            json!(true)
        );
    }

    #[test]
    fn manipulates_shortcut_flags_and_reg_values() {
        assert_eq!(
            append_cdp_flag_to_arguments(json!("--foo")).unwrap(),
            json!({ "args": "--foo --remote-debugging-port=0", "changed": true })
        );
        assert_eq!(
            strip_cdp_flag_from_arguments(json!("--foo \"--remote-debugging-port=0\" --bar"))
                .unwrap(),
            json!({ "args": "--foo --bar", "changed": true })
        );
        assert_eq!(
            parse_reg_query_value(
                json!("    Desktop    REG_EXPAND_SZ    %USERPROFILE%\\Desktop  "),
                json!("Desktop")
            )
            .unwrap(),
            json!("%USERPROFILE%\\Desktop")
        );
    }
}
