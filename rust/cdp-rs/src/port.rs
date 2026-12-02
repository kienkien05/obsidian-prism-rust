//! The Rust port of `src/cdp/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `isEligibleTarget` (`src/cdp/transport.cjs:4`).
pub fn is_eligible_target(target: serde_json::Value) -> Result<serde_json::Value, String> {
    Ok(serde_json::Value::Bool(is_eligible_target_impl(&target)))
}

/// Port of `redactSensitiveUrl` (`src/cdp/transport.cjs:47`).
pub fn redact_sensitive_url(raw_url: serde_json::Value) -> Result<serde_json::Value, String> {
    if raw_url.is_null() || crate::js::is_undefined(&raw_url) {
        return Ok(serde_json::Value::String(String::new()));
    }
    let text = js_to_string(&raw_url);
    let step1 = redact_userinfo(&text);
    let step2 = redact_query_secrets(&step1);
    Ok(serde_json::Value::String(step2))
}

/// Port of `isSwarmSidecarUrl` (`src/cdp/transport.cjs:54`).
pub fn is_swarm_sidecar_url(raw_url: serde_json::Value) -> Result<serde_json::Value, String> {
    if !is_js_truthy(&raw_url) {
        return Ok(serde_json::Value::Bool(false));
    }
    let raw = js_to_string(&raw_url);
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(serde_json::Value::Bool(false));
    }
    Ok(serde_json::Value::Bool(parse_swarm_sidecar_url(trimmed)))
}

fn is_special_num_falsy(val: &serde_json::Value) -> bool {
    if let Some(obj) = val.as_object()
        && obj.len() == 1
        && let Some(serde_json::Value::String(tag)) = obj.get("$num")
    {
        return tag == "NaN" || tag == "-0";
    }
    false
}

fn is_js_truthy(val: &serde_json::Value) -> bool {
    if crate::js::is_undefined(val) || is_special_num_falsy(val) {
        return false;
    }
    match val {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        serde_json::Value::String(s) => !s.is_empty(),
        serde_json::Value::Array(_) => true,
        serde_json::Value::Object(map) => {
            if map.len() == 1
                && let Some(serde_json::Value::Array(units)) = map.get("$utf16")
            {
                return !units.is_empty();
            }
            true
        }
    }
}

fn js_to_string(val: &serde_json::Value) -> String {
    if crate::js::is_undefined(val) {
        return "undefined".to_string();
    }
    match val {
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Array(items) => items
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
        serde_json::Value::Object(map) => {
            if map.len() == 1
                && let Some(serde_json::Value::String(tag)) = map.get("$num")
            {
                return if tag == "-0" {
                    "0".to_string()
                } else {
                    tag.clone()
                };
            }
            // recorded-literal: standard JS Object.prototype.toString default for plain objects
            "[object Object]".to_string()
        }
    }
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn has_word_antigravity(text: &str) -> bool {
    let bytes = text.as_bytes();
    let needle = b"antigravity";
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

fn is_launchpad_title(title: &str) -> bool {
    title.eq_ignore_ascii_case("untitled") || title.eq_ignore_ascii_case("launchpad")
}

fn is_launchpad_url(low_url: &str) -> bool {
    let needle = "/launchpad";
    let mut start = 0;
    while let Some(pos) = low_url[start..].find(needle) {
        let mut idx = start + pos + needle.len();
        if low_url[idx..].starts_with(".html") {
            idx += 5;
        }
        if idx == low_url.len() || matches!(low_url.as_bytes()[idx], b'?' | b'#') {
            return true;
        }
        start += pos + 1;
    }
    false
}

fn match_local_http_url(url: &str) -> Option<(&'static str, &str)> {
    let lower = url.to_ascii_lowercase();
    let (scheme, rest_idx) = if lower.starts_with("https://") {
        ("https", 8)
    } else if lower.starts_with("http://") {
        ("http", 7)
    } else {
        return None;
    };
    let rest_low = &lower[rest_idx..];
    let host_len = if rest_low.starts_with("127.0.0.1") || rest_low.starts_with("localhost") {
        9
    } else if rest_low.starts_with("[::1]") {
        5
    } else {
        return None;
    };
    let mut cursor = rest_idx + host_len;
    let bytes = url.as_bytes();
    if cursor < bytes.len() && bytes[cursor] == b':' {
        cursor += 1;
        let digit_start = cursor;
        while cursor < bytes.len() && bytes[cursor].is_ascii_digit() {
            cursor += 1;
        }
        if cursor == digit_start {
            return None;
        }
    }
    if cursor == bytes.len() {
        return Some((scheme, ""));
    }
    match bytes[cursor] {
        b'/' => {
            let end = url[cursor..]
                .find(['?', '#'])
                .map_or(url.len(), |i| cursor + i);
            Some((scheme, &url[cursor..end]))
        }
        b'?' | b'#' => Some((scheme, "")),
        _ => None,
    }
}

fn is_blocked_pathname(pathname: &str) -> bool {
    let low = pathname.to_ascii_lowercase();
    for prefix in ["/viewer", "/sandbox", "/stream", "/api"] {
        if let Some(after) = low.strip_prefix(prefix)
            && (after.is_empty() || after.starts_with('/'))
        {
            return true;
        }
    }
    false
}

fn is_eligible_target_impl(target: &serde_json::Value) -> bool {
    if !is_js_truthy(target) {
        return false;
    }
    let Some(map) = target.as_object() else {
        return false;
    };
    if map.get("type").and_then(|v| v.as_str()) != Some("page") {
        return false;
    }
    if !map.get("webSocketDebuggerUrl").is_some_and(is_js_truthy) {
        return false;
    }
    let url = match map.get("url") {
        Some(v) if is_js_truthy(v) => js_to_string(v).trim().to_string(),
        _ => String::new(),
    };
    let title = match map.get("title") {
        Some(v) if is_js_truthy(v) => js_to_string(v).trim().to_string(),
        _ => String::new(),
    };
    if url.is_empty() {
        return false;
    }
    let low_url = url.to_ascii_lowercase();
    for prefix in [
        "devtools://",
        "data:",
        "about:",
        "chrome:",
        "chrome-extension:",
        "edge:",
        "blob:",
        "plugin:",
    ] {
        if low_url.starts_with(prefix) {
            return false;
        }
    }
    if is_launchpad_title(&title) || is_launchpad_url(&low_url) {
        return false;
    }
    if low_url.starts_with("vscode-file://") || low_url.starts_with("app://") {
        return true;
    }
    if low_url.starts_with("file://") {
        return low_url.contains("workbench")
            || low_url.contains("antigravity")
            || has_word_antigravity(&title);
    }
    let Some((scheme, pathname)) = match_local_http_url(&url) else {
        return false;
    };
    if is_blocked_pathname(pathname) {
        return false;
    }
    if has_word_antigravity(&title) {
        return true;
    }
    scheme == "https" && (title.is_empty() || title.starts_with("127.0.0.1"))
}

fn redact_userinfo(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        let rest = &input[i..];
        let scheme_len = if rest
            .get(..8)
            .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
        {
            8
        } else if rest
            .get(..7)
            .is_some_and(|s| s.eq_ignore_ascii_case("http://"))
        {
            7
        } else {
            let ch = rest.chars().next().expect("non-empty slice");
            out.push(ch);
            i += ch.len_utf8();
            continue;
        };

        let after_scheme = &rest[scheme_len..];
        let mut found_colon = None;
        let mut found_at = None;
        for (offset, ch) in after_scheme.char_indices() {
            if ch == '/' || ch.is_whitespace() {
                break;
            }
            if ch == '@' {
                if let Some(colon_idx) = found_colon
                    && offset > colon_idx + 1
                {
                    found_at = Some(offset);
                }
                break;
            }
            if ch == ':' {
                if found_colon.is_some() || offset == 0 {
                    break;
                }
                found_colon = Some(offset);
            }
        }
        if let Some(at_pos) = found_at {
            out.push_str(&rest[..scheme_len]);
            out.push_str("***@");
            i += scheme_len + at_pos + 1;
        } else {
            out.push_str(&rest[..scheme_len]);
            i += scheme_len;
        }
    }
    out
}

fn redact_query_secrets(input: &str) -> String {
    const KEYS: &[&str] = &["token=", "auth=", "signature=", "key=", "secret="];
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        let rest = &input[i..];
        let ch = rest.chars().next().expect("non-empty slice");
        if matches!(ch, '?' | '&') {
            let after_sep = &rest[1..];
            if let Some(matched_key) = KEYS.iter().find(|k| {
                after_sep
                    .get(..k.len())
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case(k))
            }) {
                let value_start = 1 + matched_key.len();
                let value_slice = &rest[value_start..];
                let mut value_len = 0;
                for (offset, vch) in value_slice.char_indices() {
                    if matches!(vch, '&' | '#' | '"' | '\'') || vch.is_whitespace() {
                        break;
                    }
                    value_len = offset + vch.len_utf8();
                }
                if value_len > 0 {
                    out.push_str(&rest[..value_start]);
                    out.push_str("<REDACTED>");
                    i += value_start + value_len;
                    continue;
                }
            }
        }
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn parse_swarm_sidecar_url(trimmed: &str) -> bool {
    let Some(prefix) = trimmed.get(..9) else {
        return false;
    };
    if !prefix.eq_ignore_ascii_case("plugin://") {
        return false;
    }
    let rest = &trimmed[9..];
    let (authority, path_and_more) = match rest.find(['/', '?', '#']) {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, ""),
    };
    if authority.contains('@') || authority.contains(':') {
        return false;
    }
    let Some(digits) = authority.strip_prefix("swarm--swarm_board-") else {
        return false;
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    path_and_more == "/" || path_and_more.starts_with("/?") || path_and_more.starts_with("/#")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn target_filtering_matches_contract() {
        assert_eq!(
            is_eligible_target(json!({
                "type": "page",
                "webSocketDebuggerUrl": "ws://127.0.0.1:9000/devtools/page/1",
                "url": "https://127.0.0.1:8080/workbench",
                "title": "Antigravity"
            }))
            .unwrap(),
            json!(true)
        );
        assert_eq!(
            is_eligible_target(json!({
                "type": "page",
                "webSocketDebuggerUrl": "ws://127.0.0.1:9000/devtools/page/2",
                "url": "https://127.0.0.1:8080/sandbox/app",
                "title": "Antigravity"
            }))
            .unwrap(),
            json!(false)
        );
        assert_eq!(
            is_eligible_target(json!({
                "type": "page",
                "webSocketDebuggerUrl": "ws://127.0.0.1:9000/devtools/page/3",
                "url": "plugin://swarm--swarm_board-1/",
                "title": "Swarm"
            }))
            .unwrap(),
            json!(false)
        );
    }

    #[test]
    fn redacts_credentials_and_tokens() {
        assert_eq!(
            redact_sensitive_url(json!(
                "https://alice:s3cr3t@127.0.0.1:8080/ws?token=abc&ok=1&SECRET=xyz#frag"
            ))
            .unwrap(),
            json!("https://***@127.0.0.1:8080/ws?token=<REDACTED>&ok=1&SECRET=<REDACTED>#frag")
        );
    }

    #[test]
    fn matches_swarm_sidecar_url() {
        assert_eq!(
            is_swarm_sidecar_url(json!("plugin://swarm--swarm_board-42/")).unwrap(),
            json!(true)
        );
        assert_eq!(
            is_swarm_sidecar_url(json!("plugin://swarm--swarm_board-42/sub")).unwrap(),
            json!(false)
        );
        assert_eq!(
            is_swarm_sidecar_url(json!("plugin://swarm--swarm_board-42:90/")).unwrap(),
            json!(false)
        );
    }
}
