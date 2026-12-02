//! The Rust port of `src/security/` (`net-guard.mjs` + `win-picker.mjs`).

#![forbid(unsafe_code)]

use serde_json::Value;
use std::path::{Component, Path, PathBuf};

fn js_to_string(v: &Value) -> String {
    if crate::js::is_undefined(v) {
        return String::new();
    }
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => if *b { "true" } else { "false" }.into(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(arr) => arr.iter().map(js_to_string).collect::<Vec<_>>().join(","),
        Value::Object(_) => String::from("[object Object]"), // recorded-literal: standard JS Object.prototype.toString default for plain objects
    }
}

fn js_to_number(v: &Value) -> f64 {
    if crate::js::is_undefined(v) {
        return f64::NAN;
    }
    match v {
        Value::Null | Value::Bool(false) => 0.0,
        Value::Bool(true) => 1.0,
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        Value::Array(arr) if arr.is_empty() => 0.0,
        Value::Array(arr) if arr.len() == 1 => js_to_number(&arr[0]),
        _ => f64::NAN,
    }
}

fn strict_eq_num(v: &Value, target: i64) -> bool {
    match v {
        Value::Number(n) => n.as_i64() == Some(target) || n.as_f64() == Some(target as f64),
        _ => false,
    }
}

fn parse_ipv4_str(s: &str) -> Option<[u16; 4]> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    let mut out = [0u16; 4];
    for (i, p) in parts.iter().enumerate() {
        if p.is_empty() || p.len() > 3 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let n: u16 = p.parse().ok()?;
        if n > 255 {
            return None;
        }
        out[i] = n;
    }
    Some(out)
}

fn parse_ipv6_str(raw: &str) -> Option<[u16; 8]> {
    let mut s = raw.trim().to_ascii_lowercase();
    if let Some(stripped) = s.strip_prefix('[') {
        s = stripped.to_string();
    }
    if let Some(stripped) = s.strip_suffix(']') {
        s = stripped.to_string();
    }
    if let Some(idx) = s.find('%') {
        s.truncate(idx);
    }
    if !s.contains(':') {
        return None;
    }

    let mut ipv4_tail: Option<[u16; 2]> = None;
    if let Some(last_colon) = s.rfind(':') {
        let tail_part = &s[last_colon + 1..];
        if tail_part.contains('.') {
            let octets = parse_ipv4_str(tail_part)?;
            ipv4_tail = Some([(octets[0] << 8) | octets[1], (octets[2] << 8) | octets[3]]);
            let cut = if last_colon > 0 && s.as_bytes()[last_colon - 1] == b':' {
                last_colon + 1
            } else {
                last_colon
            };
            s.truncate(cut);
        }
    }

    let target_groups = if ipv4_tail.is_some() { 6 } else { 8 };
    let groups: Vec<&str> = if let Some(dbl_idx) = s.find("::") {
        if s[dbl_idx + 2..].contains("::") {
            return None;
        }
        let left_str = &s[..dbl_idx];
        let right_str = &s[dbl_idx + 2..];
        let left: Vec<&str> = if left_str.is_empty() {
            vec![]
        } else {
            left_str.split(':').collect()
        };
        let right: Vec<&str> = if right_str.is_empty() {
            vec![]
        } else {
            right_str.split(':').collect()
        };
        if left.len() + right.len() >= target_groups {
            return None;
        }
        let missing = target_groups - left.len() - right.len();
        let mut combined = left;
        combined.extend(std::iter::repeat_n("0", missing));
        combined.extend(right);
        combined
    } else {
        let parts: Vec<&str> = s.split(':').collect();
        if parts.len() != target_groups {
            return None;
        }
        parts
    };

    let mut hextets = [0u16; 8];
    let mut len = 0usize;
    for g in groups {
        if g.is_empty() || g.len() > 4 || !g.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        hextets[len] = u16::from_str_radix(g, 16).ok()?;
        len += 1;
    }
    if let Some([hi, lo]) = ipv4_tail {
        hextets[len] = hi;
        hextets[len + 1] = lo;
        len += 2;
    }
    if len == 8 { Some(hextets) } else { None }
}

fn extract_embedded_ipv4(h: &[u16; 8]) -> Option<[u16; 4]> {
    let is_v4_mapped = h[0..5].iter().all(|&x| x == 0) && h[5] == 0xffff;
    let is_v4_translated = h[0..4].iter().all(|&x| x == 0) && h[4] == 0xffff && h[5] == 0;
    let is_v4_compat = h[0..6].iter().all(|&x| x == 0);
    let is_nat64 =
        h[0] == 0x0064 && h[1] == 0xff9b && (h[2..6].iter().all(|&x| x == 0) || h[2] == 0x0001);
    if is_v4_mapped || is_v4_translated || is_v4_compat || is_nat64 {
        return Some([h[6] >> 8, h[6] & 0xff, h[7] >> 8, h[7] & 0xff]);
    }
    if h[0] == 0x2002 {
        return Some([h[1] >> 8, h[1] & 0xff, h[2] >> 8, h[2] & 0xff]);
    }
    None
}

fn blocked_cloud_octets(a: u16, b: u16, c: u16, d: u16) -> bool {
    a == 0 || (a == 169 && b == 254) || (a == 100 && b == 100 && c == 100 && d == 200) || a >= 224
}

fn private_loopback_octets(a: u16, b: u16, c: u16, d: u16) -> bool {
    blocked_cloud_octets(a, b, c, d)
        || a == 127
        || a == 10
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && b == 168)
        || (a == 100 && (64..=127).contains(&b))
}

fn normalize_host(raw: &Value) -> String {
    let mut s = js_to_string(raw).to_ascii_lowercase();
    if let Some(stripped) = s.strip_prefix('[') {
        s = stripped.to_string();
    }
    if let Some(stripped) = s.strip_suffix(']') {
        s = stripped.to_string();
    }
    s.trim_end_matches('.').to_string()
}

/// Port of `parseIpv4Octets` (`src/security/net-guard.mjs:12`).
pub fn parse_ipv4_octets(raw: Value) -> Result<Value, String> {
    let s = if raw.is_null() || crate::js::is_undefined(&raw) {
        String::new()
    } else {
        js_to_string(&raw)
    };
    Ok(match parse_ipv4_str(&s) {
        Some(o) => Value::Array(o.into_iter().map(Value::from).collect()),
        None => Value::Null,
    })
}

/// Port of `isBlockedCloudOrUnspecifiedIpv4` (`src/security/net-guard.mjs:25`).
pub fn is_blocked_cloud_or_unspecified_ipv4(
    a: Value,
    b: Value,
    c: Value,
    d: Value,
) -> Result<Value, String> {
    let blocked = strict_eq_num(&a, 0)
        || (strict_eq_num(&a, 169) && strict_eq_num(&b, 254))
        || (strict_eq_num(&a, 100)
            && strict_eq_num(&b, 100)
            && strict_eq_num(&c, 100)
            && strict_eq_num(&d, 200))
        || js_to_number(&a) >= 224.0;
    Ok(Value::Bool(blocked))
}

/// Port of `isPrivateOrLoopbackIpv4` (`src/security/net-guard.mjs:33`).
pub fn is_private_or_loopback_ipv4(
    a: Value,
    b: Value,
    c: Value,
    d: Value,
) -> Result<Value, String> {
    if is_blocked_cloud_or_unspecified_ipv4(a.clone(), b.clone(), c.clone(), d.clone())?
        == Value::Bool(true)
    {
        return Ok(Value::Bool(true));
    }
    let bn = js_to_number(&b);
    let an = js_to_number(&a);
    let priv_v4 = strict_eq_num(&a, 127)
        || strict_eq_num(&a, 10)
        || (strict_eq_num(&a, 172) && (16.0..=31.0).contains(&bn))
        || (strict_eq_num(&a, 192) && strict_eq_num(&b, 168))
        || (strict_eq_num(&a, 100) && (64.0..=127.0).contains(&bn))
        || an >= 224.0;
    Ok(Value::Bool(priv_v4))
}

/// Port of `parseIpv6Hextets` (`src/security/net-guard.mjs:44`).
pub fn parse_ipv6_hextets(raw: Value) -> Result<Value, String> {
    let s = if raw.is_null() || crate::js::is_undefined(&raw) {
        String::new()
    } else {
        js_to_string(&raw)
    };
    Ok(match parse_ipv6_str(&s) {
        Some(h) => Value::Array(h.into_iter().map(Value::from).collect()),
        None => Value::Null,
    })
}

/// Port of `isExplicitLoopbackHost` (`src/security/net-guard.mjs:109`).
pub fn is_explicit_loopback_host(raw_host: Value) -> Result<Value, String> {
    let host = if raw_host.is_null() || crate::js::is_undefined(&raw_host) {
        String::new()
    } else {
        let mut s = js_to_string(&raw_host).trim().to_ascii_lowercase();
        if let Some(st) = s.strip_prefix('[') {
            s = st.to_string();
        }
        if let Some(st) = s.strip_suffix(']') {
            s = st.to_string();
        }
        s.trim_end_matches('.').to_string()
    };
    if host.is_empty() {
        return Ok(Value::Bool(false));
    }
    if host == "localhost" || host.ends_with(".localhost") {
        return Ok(Value::Bool(true));
    }
    if let Some(v4) = parse_ipv4_str(&host) {
        return Ok(Value::Bool(v4[0] == 127));
    }
    if host.contains(':')
        && let Some(h) = parse_ipv6_str(&host)
    {
        return Ok(Value::Bool(h == [0, 0, 0, 0, 0, 0, 0, 1]));
    }
    Ok(Value::Bool(false))
}

/// Port of `isBlockedSsrfHost` (`src/security/net-guard.mjs:126`).
pub fn is_blocked_ssrf_host(raw_host: Value) -> Result<Value, String> {
    let is_falsy = raw_host.is_null()
        || crate::js::is_undefined(&raw_host)
        || raw_host == Value::Bool(false)
        || matches!(&raw_host, Value::Number(n) if n.as_f64() == Some(0.0))
        || matches!(&raw_host, Value::String(s) if s.is_empty());
    let host = if is_falsy {
        String::new()
    } else {
        normalize_host(&raw_host)
    };
    if host.is_empty() {
        return Ok(Value::Bool(true));
    }
    if host == "metadata.google.internal"
        || host.ends_with(".metadata.google.internal")
        || host == "metadata.goog"
        || host == "metadata"
        || host == "instance-data"
    {
        return Ok(Value::Bool(true));
    }
    if let Some(v4) = parse_ipv4_str(&host) {
        return Ok(Value::Bool(blocked_cloud_octets(
            v4[0], v4[1], v4[2], v4[3],
        )));
    }
    if host.contains(':') {
        let Some(h) = parse_ipv6_str(&host) else {
            return Ok(Value::Bool(true));
        };
        if h.iter().all(|&x| x == 0) {
            return Ok(Value::Bool(true));
        }
        if h == [0, 0, 0, 0, 0, 0, 0, 1] {
            return Ok(Value::Bool(false));
        }
        if (h[0] & 0xffc0) == 0xfe80
            || (h[0] & 0xff00) == 0xff00
            || (h[0] == 0xfd00 && h[1] == 0x0ec2)
        {
            return Ok(Value::Bool(true));
        }
        if let Some(emb) = extract_embedded_ipv4(&h)
            && blocked_cloud_octets(emb[0], emb[1], emb[2], emb[3])
        {
            return Ok(Value::Bool(true));
        }
    }
    Ok(Value::Bool(false))
}

/// Port of `isPrivateOrReservedIp` (`src/security/net-guard.mjs:163`).
pub fn is_private_or_reserved_ip(raw_ip: Value) -> Result<Value, String> {
    let ip = if raw_ip.is_null() || crate::js::is_undefined(&raw_ip) {
        String::new()
    } else {
        let mut s = js_to_string(&raw_ip).trim().to_ascii_lowercase();
        if let Some(st) = s.strip_prefix('[') {
            s = st.to_string();
        }
        if let Some(st) = s.strip_suffix(']') {
            s = st.to_string();
        }
        s
    };
    if ip.is_empty() {
        return Ok(Value::Bool(true));
    }
    if let Some(v4) = parse_ipv4_str(&ip) {
        return Ok(Value::Bool(private_loopback_octets(
            v4[0], v4[1], v4[2], v4[3],
        )));
    }
    if ip.contains(':') {
        let Some(h) = parse_ipv6_str(&ip) else {
            return Ok(Value::Bool(true));
        };
        if h.iter().all(|&x| x == 0) || h == [0, 0, 0, 0, 0, 0, 0, 1] {
            return Ok(Value::Bool(true));
        }
        if (h[0] & 0xfe00) == 0xfc00 || (h[0] & 0xffc0) == 0xfe80 || (h[0] & 0xff00) == 0xff00 {
            return Ok(Value::Bool(true));
        }
        if let Some(emb) = extract_embedded_ipv4(&h)
            && private_loopback_octets(emb[0], emb[1], emb[2], emb[3])
        {
            return Ok(Value::Bool(true));
        }
        return Ok(Value::Bool(false));
    }
    Ok(Value::Bool(true))
}

fn is_safe_regular_file(path: &Path) -> bool {
    match std::fs::symlink_metadata(path) {
        Ok(md) => !md.file_type().is_symlink() && md.is_file(),
        Err(_) => false,
    }
}

fn abs_path(raw: &str) -> PathBuf {
    let p = Path::new(raw);
    let joined = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(p)
    };
    let mut out = PathBuf::new();
    for comp in joined.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Port of `resolveWindowsWatcherExePath` (`src/security/win-picker.mjs:25`).
pub fn resolve_windows_watcher_exe_path(opts: Value) -> Result<Value, String> {
    let opts_val = if opts.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'env')".into());
    } else if crate::js::is_undefined(&opts) {
        Value::Object(serde_json::Map::new())
    } else {
        opts
    };

    const EXE_NAME: &str = "obsidian-prism-watcher.exe";
    if let Some(obj) = opts_val.as_object()
        && let Some(explicit) = obj.get("watcherExePath")
    {
        let s = js_to_string(explicit);
        if explicit.is_null() || explicit == &Value::Bool(false) || s.is_empty() {
            return Ok(Value::Null);
        }
        let p = abs_path(&s);
        return Ok(if is_safe_regular_file(&p) {
            Value::String(p.to_string_lossy().into_owned())
        } else {
            Value::Null
        });
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    let env_obj = opts_val.get("env").and_then(|v| v.as_object());
    let env_get = |k: &str| -> Option<String> {
        if let Some(m) = env_obj {
            m.get(k).and_then(|v| v.as_str()).map(|s| s.to_string())
        } else {
            std::env::var(k).ok()
        }
    };

    if let Some(ex) = env_get("AG_PRISM_WATCHER_EXE")
        && !ex.trim().is_empty()
    {
        candidates.push(PathBuf::from(ex.trim()));
    }
    let local_app_data = env_get("LOCALAPPDATA")
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| {
            let home = env_get("USERPROFILE")
                .or_else(|| env_get("HOME"))
                .unwrap_or_else(|| ".".into());
            PathBuf::from(home)
                .join("AppData")
                .join("Local")
                .to_string_lossy()
                .into_owned()
        });
    candidates.push(
        PathBuf::from(local_app_data)
            .join("obsidian-prism")
            .join(EXE_NAME),
    );

    if let Some(rd) = opts_val.get("rootDir").and_then(|v| v.as_str())
        && !rd.trim().is_empty()
    {
        candidates.push(PathBuf::from(rd.trim()).join(EXE_NAME));
    }

    for cand in candidates {
        let p = abs_path(&cand.to_string_lossy());
        if is_safe_regular_file(&p) {
            return Ok(Value::String(p.to_string_lossy().into_owned()));
        }
    }
    Ok(Value::Null)
}

fn decode_base64_str(input: &str) -> Option<Vec<u8>> {
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !matches!(b, b'\r' | b'\n'))
        .collect();
    if clean.is_empty() {
        return Some(Vec::new());
    }
    let mut out = Vec::with_capacity((clean.len() * 3) / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    for b in clean {
        if b == b'=' {
            break;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

/// Port of `decodeBase64Utf8Path` (`src/security/win-picker.mjs:56`).
pub fn decode_base64_utf8_path(raw_stdout: Value) -> Result<Value, String> {
    let raw = if raw_stdout.is_null() || crate::js::is_undefined(&raw_stdout) {
        String::new()
    } else {
        js_to_string(&raw_stdout)
    };
    let b64 = raw.trim();
    if b64.is_empty() {
        return Ok(Value::String(String::new()));
    }
    let valid_b64_chars = b64
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'\r' | b'\n'));
    if !valid_b64_chars {
        return Ok(Value::String(b64.to_string()));
    }
    let out = match decode_base64_str(b64) {
        Some(bytes) => String::from_utf8_lossy(&bytes).trim().to_string(),
        None => String::new(),
    };
    Ok(Value::String(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards_ssrf_and_decodes_base64_paths() {
        assert_eq!(
            parse_ipv4_octets(Value::String("127.0.0.1".into())).unwrap(),
            serde_json::json!([127, 0, 0, 1])
        );
        assert_eq!(
            is_blocked_ssrf_host(Value::String("169.254.169.254".into())).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            is_blocked_ssrf_host(Value::String("::1".into())).unwrap(),
            Value::Bool(false)
        );
        assert_eq!(
            is_explicit_loopback_host(Value::String("[::1]".into())).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            is_private_or_reserved_ip(Value::String("::ffff:10.0.0.1".into())).unwrap(),
            Value::Bool(true)
        );
        assert_eq!(
            decode_base64_utf8_path(Value::String("QzpcVGVtcA==".into())).unwrap(),
            Value::String(r"C:\Temp".into())
        );
    }
}
