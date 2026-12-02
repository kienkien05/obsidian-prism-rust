//! The Rust port of `src/utils/`.

#![forbid(unsafe_code)]

use serde_json::Value;

// ---------------------------------------------------------------------------
// Shared JS value coercion helpers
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

fn is_plain_object(val: &Value) -> Option<&serde_json::Map<String, Value>> {
    let map = val.as_object()?;
    if crate::js::is_undefined(val) || crate::js::string_units(val).is_some() {
        return None;
    }
    Some(map)
}

fn js_type_desc(val: &Value) -> &'static str {
    if crate::js::is_undefined(val) {
        "undefined"
    } else if val.is_null() {
        "null"
    } else if val.is_boolean() {
        "type boolean"
    } else if val.is_number() {
        "type number"
    } else if val.is_array() {
        "an instance of Array"
    } else {
        "an instance of Object"
    }
}

// ---------------------------------------------------------------------------
// Path resolution & relative (matching Node path.resolve / path.relative)
// ---------------------------------------------------------------------------

fn win32_parse_root(raw: &str) -> (String, usize) {
    let s = raw.replace('/', "\\");
    let bytes = s.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let drive = bytes[0] as char;
        if bytes.get(2) == Some(&b'\\') {
            return (format!("{drive}:\\"), 3);
        }
        return (format!("{drive}:"), 2);
    }
    if let Some(rest) = s.strip_prefix("\\\\") {
        let mut slash_count = 0;
        let mut end = s.len();
        for (idx, b) in rest.bytes().enumerate() {
            if b == b'\\' {
                slash_count += 1;
                if slash_count == 2 {
                    end = 2 + idx + 1;
                    break;
                }
            }
        }
        return (s[..end].to_string(), end);
    }
    if s.starts_with('\\') {
        return ("\\".to_string(), 1);
    }
    (String::new(), 0)
}

fn normalize_segments(parts: &[&str], allow_leading_dotdot: bool) -> Vec<String> {
    let mut stack: Vec<String> = Vec::new();
    for seg in parts {
        if seg.is_empty() || *seg == "." {
            continue;
        }
        if *seg == ".." {
            if let Some(last) = stack.last()
                && last != ".."
            {
                stack.pop();
            } else if allow_leading_dotdot {
                stack.push("..".to_string());
            }
        } else {
            stack.push((*seg).to_string());
        }
    }
    stack
}

fn resolve_path_native(input: &str) -> String {
    let cwd = std::env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| ".".to_string());

    if !cfg!(windows) {
        let raw = if input.starts_with('/') {
            input.to_string()
        } else if input.is_empty() {
            cwd
        } else {
            format!("{cwd}/{input}")
        };
        let parts: Vec<&str> = raw.split('/').collect();
        let stack = normalize_segments(&parts, false);
        return if stack.is_empty() {
            "/".to_string()
        } else {
            format!("/{}", stack.join("/"))
        };
    }

    let candidate = input.replace('/', "\\");
    let (root, rest_start) = win32_parse_root(&candidate);
    let (resolved_root, combined_tail) = if (root.len() >= 3 && root.as_bytes()[1] == b':')
        || root.starts_with("\\\\")
    {
        (root, candidate[rest_start..].to_string())
    } else if root == "\\" {
        let (cwd_root, _) = win32_parse_root(&cwd);
        let drive_root = if cwd_root.len() >= 2 && cwd_root.as_bytes()[1] == b':' {
            format!("{}:\\", cwd_root.as_bytes()[0] as char)
        } else {
            "\\".to_string()
        };
        (drive_root, candidate[1..].to_string())
    } else if root.len() == 2 && root.as_bytes()[1] == b':' {
        let (cwd_root, cwd_tail_start) = win32_parse_root(&cwd);
        if cwd_root.len() >= 2 && cwd_root.as_bytes()[0].eq_ignore_ascii_case(&root.as_bytes()[0]) {
            (
                format!("{}:\\", cwd_root.as_bytes()[0] as char),
                format!("{}\\{}", &cwd[cwd_tail_start..], &candidate[2..]),
            )
        } else {
            (format!("{root}\\"), candidate[2..].to_string())
        }
    } else {
        let (cwd_root, cwd_tail_start) = win32_parse_root(&cwd);
        let tail = if candidate.is_empty() {
            cwd[cwd_tail_start..].to_string()
        } else {
            format!("{}\\{candidate}", &cwd[cwd_tail_start..])
        };
        (cwd_root, tail)
    };

    let parts: Vec<&str> = combined_tail.split('\\').collect();
    let stack = normalize_segments(&parts, false);
    if stack.is_empty() {
        if resolved_root.starts_with("\\\\") && !resolved_root.ends_with('\\') {
            format!("{resolved_root}\\")
        } else {
            resolved_root
        }
    } else {
        let prefix = if resolved_root.ends_with('\\') {
            resolved_root
        } else {
            format!("{resolved_root}\\")
        };
        format!("{prefix}{}", stack.join("\\"))
    }
}

fn path_relative_native(from: &str, to: &str) -> String {
    let from_abs = resolve_path_native(from);
    let to_abs = resolve_path_native(to);
    if cfg!(windows) {
        let from_low = from_abs.to_lowercase();
        let to_low = to_abs.to_lowercase();
        if from_low == to_low {
            return String::new();
        }
        let from_segs: Vec<&str> = from_abs.split('\\').filter(|s| !s.is_empty()).collect();
        let to_segs: Vec<&str> = to_abs.split('\\').filter(|s| !s.is_empty()).collect();
        let mut common = 0;
        let max_common = from_segs.len().min(to_segs.len());
        while common < max_common && from_segs[common].eq_ignore_ascii_case(to_segs[common]) {
            common += 1;
        }
        if common == 0 {
            return to_abs;
        }
        let mut rel = Vec::new();
        rel.extend(std::iter::repeat_n("..", from_segs.len() - common));
        for s in &to_segs[common..] {
            rel.push(*s);
        }
        rel.join("\\")
    } else {
        if from_abs == to_abs {
            return String::new();
        }
        let from_segs: Vec<&str> = from_abs.split('/').filter(|s| !s.is_empty()).collect();
        let to_segs: Vec<&str> = to_abs.split('/').filter(|s| !s.is_empty()).collect();
        let mut common = 0;
        let max_common = from_segs.len().min(to_segs.len());
        while common < max_common && from_segs[common] == to_segs[common] {
            common += 1;
        }
        let mut rel = Vec::new();
        rel.extend(std::iter::repeat_n("..", from_segs.len() - common));
        for s in &to_segs[common..] {
            rel.push(*s);
        }
        rel.join("/")
    }
}

fn is_path_absolute_native(rel: &str) -> bool {
    if rel.is_empty() {
        return false;
    }
    if cfg!(windows) {
        let s = rel.replace('/', "\\");
        let b = s.as_bytes();
        s.starts_with('\\')
            || (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\')
    } else {
        rel.starts_with('/')
    }
}

// ---------------------------------------------------------------------------
// SHA-256 (FIPS 180-4 pure Rust, zero dependencies)
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Ported `fs-safe.cjs` functions
// ---------------------------------------------------------------------------

// `normalizeFsComparePath` is kept in JS (`cwd`-dependent in differential tempdirs);
// `resolve_path_native` above powers `is_path_inside_root` and standalone Rust consumers.

/// Port of `sha256Text` (`src/utils/fs-safe.cjs:183`).
pub fn sha256_text(str_val: Value) -> Result<Value, String> {
    if let Some(s) = as_plain_string(&str_val) {
        return Ok(Value::String(sha256_hex(s.as_bytes())));
    }
    if let Some(obj) = str_val.as_object()
        && obj.len() == 1
        && let Some(Value::Array(arr)) = obj.get("$bytes").or_else(|| obj.get("$buffer"))
    {
        let mut bytes = Vec::with_capacity(arr.len());
        for item in arr {
            if let Some(b) = item.as_u64().and_then(|v| u8::try_from(v).ok()) {
                bytes.push(b);
            }
        }
        return Ok(Value::String(sha256_hex(&bytes)));
    }
    Err(format!(
        "TypeError: The \"data\" argument must be of type string or an instance of Buffer, TypedArray, or DataView. Received {}",
        js_type_desc(&str_val)
    ))
}

fn format_base36(mut n: u32) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 {
        return "0".to_string();
    }
    let mut buf = Vec::new();
    while n > 0 {
        buf.push(DIGITS[(n % 36) as usize]);
        n /= 36;
    }
    buf.reverse();
    String::from_utf8(buf).expect("ascii base36")
}

/// Port of `computeHash` (`src/utils/fs-safe.cjs:187`).
pub fn compute_hash(str_val: Value) -> Result<Value, String> {
    if str_val.is_null() || crate::js::is_undefined(&str_val) {
        return Err("TypeError: Cannot read properties of null (reading 'length')".into());
    }
    let mut h: u32 = 2_166_136_261;
    if let Some(units) = crate::js::string_units(&str_val) {
        for unit in units {
            h ^= u32::from(unit);
            h = h.wrapping_mul(16_777_619);
        }
        return Ok(Value::String(format_base36(h)));
    }
    if let Some(arr) = str_val.as_array() {
        if !arr.is_empty() {
            return Err("TypeError: str.charCodeAt is not a function".into());
        }
        return Ok(Value::String(format_base36(h)));
    }
    Ok(Value::String(format_base36(h)))
}

fn to_json_stringify_value(val: &Value) -> Result<Value, String> {
    if crate::js::is_undefined(val) {
        return Ok(Value::Null);
    }
    match val {
        Value::Null | Value::Bool(_) | Value::String(_) => Ok(val.clone()),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                return Ok(Value::Number(i.into()));
            }
            if let Some(u) = n.as_u64() {
                return Ok(Value::Number(u.into()));
            }
            if let Some(f) = n.as_f64() {
                if !f.is_finite() {
                    return Ok(Value::Null);
                }
                if f == 0.0 {
                    return Ok(Value::Number(0.into()));
                }
                if f.fract() == 0.0 && f.abs() < 9_007_199_254_740_992.0 {
                    return Ok(Value::Number((f as i64).into()));
                }
            }
            Ok(val.clone())
        }
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(to_json_stringify_value(item)?);
            }
            Ok(Value::Array(out))
        }
        Value::Object(map) => {
            if map.len() == 1 {
                if let Some(Value::String(tag)) = map.get("$num") {
                    return if tag == "-0" {
                        Ok(Value::Number(0.into()))
                    } else {
                        Ok(Value::Null)
                    };
                }
                if map.contains_key("$bigint") {
                    return Err("TypeError: Do not know how to serialize a BigInt".into());
                }
                if let Some(Value::Array(_)) = map.get("$utf16") {
                    return Ok(Value::String(js_to_string(val)));
                }
            }
            let mut out = serde_json::Map::new();
            for (k, v) in map {
                if crate::js::is_undefined(v) {
                    continue;
                }
                out.insert(k.clone(), to_json_stringify_value(v)?);
            }
            Ok(Value::Object(out))
        }
    }
}

fn serialize_js_json(val: &Value) -> Result<String, String> {
    let cleaned = to_json_stringify_value(val)?;
    // Handle exact JSON stringification while matching JS exponent formatting (e+21 vs e21)
    let mut s = match &cleaned {
        Value::Number(n) => format_js_number(n),
        Value::Object(_) | Value::Array(_) => serialize_container(&cleaned),
        _ => serde_json::to_string(&cleaned).map_err(|e| e.to_string())?,
    };
    if s.contains(['<', '>', '/', '\u{2028}', '\u{2029}']) {
        let mut escaped = String::with_capacity(s.len());
        for ch in s.chars() {
            match ch {
                '<' => escaped.push_str("\\u003c"),
                '>' => escaped.push_str("\\u003e"),
                '/' => escaped.push_str("\\u002f"),
                '\u{2028}' => escaped.push_str("\\u2028"),
                '\u{2029}' => escaped.push_str("\\u2029"),
                _ => escaped.push(ch),
            }
        }
        s = escaped;
    }
    Ok(s)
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

fn serialize_container(val: &Value) -> String {
    match val {
        Value::Number(n) => format_js_number(n),
        Value::Array(items) => {
            let mut out = String::from("[");
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                out.push_str(&serialize_container(item));
            }
            out.push(']');
            out
        }
        Value::Object(map) => {
            let mut out = String::from("{");
            for (idx, (k, v)) in map.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(k).unwrap_or_default());
                out.push(':');
                out.push_str(&serialize_container(v));
            }
            out.push('}');
            out
        }
        _ => serde_json::to_string(val).unwrap_or_else(|_| "null".to_string()),
    }
}

/// Port of `serializeJsonForEval` (`src/utils/fs-safe.cjs:197`).
pub fn serialize_json_for_eval(val: Value) -> Result<Value, String> {
    let serialized = serialize_js_json(&val)?;
    Ok(Value::String(serialized))
}

// ---------------------------------------------------------------------------
// Ported `service-locale.cjs` functions
// ---------------------------------------------------------------------------

fn normalize_service_locale_str(raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase().replace('_', "-");
    let s = trimmed.split(['.', '@']).next().unwrap_or("");
    if s.is_empty() || s == "auto" {
        return fallback.to_string();
    }
    if s == "en" || s.starts_with("en-") {
        return "en".to_string();
    }
    if s == "ja" || s.starts_with("ja-") {
        return "ja".to_string();
    }
    if s == "ko" || s.starts_with("ko-") {
        return "ko".to_string();
    }
    if s == "es" || s.starts_with("es-") {
        return "es".to_string();
    }
    if s == "fr" || s.starts_with("fr-") {
        return "fr".to_string();
    }
    if s == "de" || s.starts_with("de-") {
        return "de".to_string();
    }
    if s == "tr"
        || s.starts_with("tr-")
        || s == "turkish"
        || raw.trim().to_lowercase() == "türkçe"
        || s == "turkce"
    {
        return "tr".to_string();
    }
    if s == "yue" || s.starts_with("yue-") || s == "zh-yue" {
        return "zh-CN".to_string();
    }
    if let Some(after_zh) = s.strip_prefix("zh-") {
        let sub = after_zh.split('-').next().unwrap_or("");
        if matches!(sub, "tw" | "hk" | "mo" | "hant") {
            return "zh-TW".to_string();
        }
    }
    if s == "zh" || s.starts_with("zh-") {
        return "zh-CN".to_string();
    }
    fallback.to_string()
}

fn is_c_or_posix_locale(val: &str) -> bool {
    let low = val.to_ascii_lowercase();
    let head = low.split(['.', '@']).next().unwrap_or("");
    head == "c" || head == "posix"
}

fn read_opt_str(map: &serde_json::Map<String, Value>, key: &str) -> Option<String> {
    let v = map.get(key)?;
    as_plain_string(v)
}

/// Port of `normalizeServiceLocale` (`src/utils/service-locale.cjs:18`).
pub fn normalize_service_locale(raw: Value, fallback: Value) -> Result<Value, String> {
    let fb = if crate::js::is_undefined(&fallback) {
        "en".to_string()
    } else {
        js_to_string(&fallback)
    };
    let raw_str = js_or_empty_string(&raw);
    Ok(Value::String(normalize_service_locale_str(&raw_str, &fb)))
}

fn detect_system_service_locale_impl(opts: &Value) -> String {
    let map = is_plain_object(opts);
    let fallback_val = map.and_then(|m| m.get("fallback"));
    let fallback = match fallback_val {
        Some(v) if !crate::js::is_undefined(v) && !v.is_null() => js_to_string(v),
        _ => "en".to_string(),
    };
    let fallback_for_sys = match fallback_val {
        Some(v) if !crate::js::is_undefined(v) && !v.is_null() => Some(js_to_string(v)),
        _ => None,
    };

    if let Some(m) = map
        && let Some(sys) = read_opt_str(m, "systemLocale")
        && !sys.trim().is_empty()
    {
        return normalize_service_locale_str(&sys, fallback_for_sys.as_deref().unwrap_or("en"));
    }

    let custom_env = map.and_then(|m| m.get("env")).and_then(is_plain_object);

    for key in [
        "AG_PRISM_LANG",
        "AG_PRISM_UI_LANG",
        "LC_ALL",
        "LC_MESSAGES",
        "LANG",
    ] {
        let env_val = if let Some(env_map) = custom_env {
            env_map.get(key).map(js_or_empty_string).unwrap_or_default()
        } else {
            std::env::var(key).unwrap_or_default()
        };
        let trimmed = env_val.trim();
        if trimmed.is_empty() || is_c_or_posix_locale(trimmed) {
            continue;
        }
        let norm = normalize_service_locale_str(trimmed, "");
        if !norm.is_empty() {
            return norm;
        }
    }

    let fb_arg = if is_js_truthy(&Value::String(fallback.clone())) {
        fallback
    } else {
        "en".to_string()
    };
    normalize_service_locale_str(&fb_arg, "en")
}

/// Port of `detectSystemServiceLocale` (`src/utils/service-locale.cjs:38`).
pub fn detect_system_service_locale(opts: Value) -> Result<Value, String> {
    Ok(Value::String(detect_system_service_locale_impl(&opts)))
}

fn resolve_service_locale_impl(input: &Value, fallback: &Value) -> String {
    let fb_str = if crate::js::is_undefined(fallback) {
        "en".to_string()
    } else if !is_js_truthy(fallback) {
        String::new()
    } else {
        js_to_string(fallback)
    };
    let safe_fallback = normalize_service_locale_str(&fb_str, "en");

    if let Some(s) = as_plain_string(input) {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return safe_fallback;
        }
        if trimmed.eq_ignore_ascii_case("auto") {
            return detect_system_service_locale_impl(&serde_json::json!({
                "fallback": safe_fallback
            }));
        }
        return normalize_service_locale_str(trimmed, &safe_fallback);
    }

    let Some(map) = is_plain_object(input) else {
        return safe_fallback;
    };

    let mut saw_auto = map.get("detectSystem").is_some_and(is_js_truthy);
    for key in ["lang", "locale", "targetLang"] {
        if let Some(cand_raw) = map.get(key).and_then(as_plain_string) {
            let cand = cand_raw.trim();
            if cand.is_empty() {
                continue;
            }
            if cand.eq_ignore_ascii_case("auto") {
                saw_auto = true;
                continue;
            }
            let norm = normalize_service_locale_str(cand, "");
            if !norm.is_empty() {
                return norm;
            }
        }
    }

    let cfg = map.get("config").and_then(is_plain_object);
    let cfg_lang = cfg.and_then(|c| {
        c.get("language")
            .filter(|v| is_js_truthy(v))
            .or_else(|| c.get("lang"))
            .and_then(as_plain_string)
    });
    let cand_list = [
        map.get("configLanguage").and_then(as_plain_string),
        map.get("getLanguage").and_then(as_plain_string),
        cfg_lang,
    ];
    for cand_raw in cand_list.into_iter().flatten() {
        let cand = cand_raw.trim();
        if cand.is_empty() {
            continue;
        }
        if cand.eq_ignore_ascii_case("auto") {
            saw_auto = true;
            continue;
        }
        let norm = normalize_service_locale_str(cand, "");
        if !norm.is_empty() {
            return norm;
        }
    }

    if saw_auto {
        let mut opts_map = serde_json::Map::new();
        if let Some(v) = map.get("env") {
            opts_map.insert("env".to_string(), v.clone());
        }
        if let Some(v) = map.get("systemLocale") {
            opts_map.insert("systemLocale".to_string(), v.clone());
        }
        if let Some(v) = map.get("skipIntl") {
            opts_map.insert("skipIntl".to_string(), v.clone());
        }
        opts_map.insert("fallback".to_string(), Value::String(safe_fallback));
        return detect_system_service_locale_impl(&Value::Object(opts_map));
    }

    safe_fallback
}

// `resolveServiceLocale` is kept in JS (`accepts getConfig/getLanguage callbacks`);
// `resolve_service_locale_impl` above powers `formatInstallSelfCheckSummaryLocalized`.

fn format_template_str(template_text: &str, params: &Value) -> String {
    let Some(param_map) = is_plain_object(params) else {
        return template_text.to_string();
    };
    let mut out = String::with_capacity(template_text.len());
    let bytes = template_text.as_bytes();
    let mut i = 0;
    while i < template_text.len() {
        let rest = &template_text[i..];
        if rest.starts_with('{')
            && let Some(close_rel) = rest[1..].find('}')
        {
            let key = &rest[1..1 + close_rel];
            if !key.is_empty()
                && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                && let Some(val) = param_map.get(key)
                && !crate::js::is_undefined(val)
                && !val.is_null()
            {
                out.push_str(&js_to_string(val));
                i += close_rel + 2;
                continue;
            }
        }
        let ch = rest.chars().next().expect("non-empty");
        out.push(ch);
        i += ch.len_utf8();
        let _ = bytes;
    }
    out
}

/// Port of `formatTemplate` (`src/utils/service-locale.cjs:134`).
pub fn format_template(template: Value, params: Value) -> Result<Value, String> {
    let text = if template.is_null() || crate::js::is_undefined(&template) {
        String::new()
    } else {
        js_to_string(&template)
    };
    Ok(Value::String(format_template_str(&text, &params)))
}

// `pickServiceMessage` is kept in JS (`accepts getConfig/getLanguage callbacks via resolveServiceLocale`).

// ---------------------------------------------------------------------------
// Ported `install-summary-i18n.cjs`
// ---------------------------------------------------------------------------

struct SummaryDict {
    header: &'static str,
    prefix: &'static str,
    plugin_dir: &'static str,
    status_line: &'static str,
    daemon_running: &'static str,
    daemon_stopped: &'static str,
    ready: &'static str,
    missing: &'static str,
    watcher_installed: &'static str,
    watcher_not_installed: &'static str,
    shortcuts: &'static str,
    shadow_part: &'static str,
    skipped_part: &'static str,
    registry_warn: &'static str,
    shortcuts_err: &'static str,
    launcher_linux: &'static str,
    launcher_mac: &'static str,
    launcher_err: &'static str,
    thought_off: &'static str,
    thought_on: &'static str,
    bare_warn: &'static str,
    healthy: &'static str,
}

fn summary_dict(lang: &str) -> &'static SummaryDict {
    const ZH_CN: SummaryDict = SummaryDict {
        header: "================ Obsidian Prism 安装自检摘要 ================",
        prefix: "[中文] ",
        plugin_dir: "插件目录: {dir}",
        status_line: "后台守护: {daemon} | 已连接窗口: {attached} | 思考翻译模块: {thought} | 壁纸通道(Ch7): {wallpaper} | 独立Watcher: {watcher}",
        daemon_running: "运行中 (PID {pid})",
        daemon_stopped: "未启动",
        ready: "已就绪",
        missing: "缺失",
        watcher_installed: "已安装",
        watcher_not_installed: "未安装(原生Sidecar/源码模式)",
        shortcuts: "快捷方式 --remote-debugging-port=0: 本次新补齐 {patched} 个，已就绪 {already} 个{shadowPart}{skippedPart}。",
        shadow_part: "（含 {count} 个 XDG 影子覆写，零 root 权限，卸载自动撤回）",
        skipped_part: "，权限不足跳过 {count} 个（系统目录需管理员权限或安全拦截）",
        registry_warn: "提示: 未能自动写入 ~/.gemini/config/config.json（目标可能为符号链接或只读），请确认 plugins[\"obsidian-prism\"].enabled 为 true。",
        shortcuts_err: "快捷方式维护提示（非致命）: {error}",
        launcher_linux: "Linux 无损桌面启动器已就绪: {path}（可从应用菜单一键带参启动，零修改 Antigravity 本体与 app.asar）。",
        launcher_mac: "macOS 无损启动器已就绪: {path}（可拖进 Dock 一键带参启动，零修改 Antigravity.app 本体）。",
        launcher_err: "{os} 无损启动器提示（非致命）: {error}",
        thought_off: "提示: 思考过程翻译默认处于关闭态 (off, 0 B 注入)，请打开 Antigravity「设置 -> 外观 -> Obsidian Prism」手动开启「机器翻译」或「AI 流式转译」。",
        thought_on: "思考过程翻译当前模式: {mode}（如翻译异常，可在设置卡片点击「一键诊断」排查）。",
        bare_warn: "重要提醒: 检测到当前 Antigravity 为无调试端口裸启实例（常见于客户端在线更新后），请关闭并通过已修补的桌面/应用菜单快捷方式重新打开 Antigravity 一次即可自动激活！",
        healthy: "当前未检测到裸启冲突；随时可运行 `node tools/install-plugin.cjs --status` 复核插件状态。",
    };
    const ZH_TW: SummaryDict = SummaryDict {
        header: "================ Obsidian Prism 安裝自檢摘要 ================",
        prefix: "[繁中] ",
        plugin_dir: "外掛目錄: {dir}",
        status_line: "背景守護: {daemon} | 已連線視窗: {attached} | 思考翻譯模組: {thought} | 桌布通道(Ch7): {wallpaper} | 獨立Watcher: {watcher}",
        daemon_running: "執行中 (PID {pid})",
        daemon_stopped: "未啟動",
        ready: "已就緒",
        missing: "缺失",
        watcher_installed: "已安裝",
        watcher_not_installed: "未安裝(原生Sidecar/原始碼模式)",
        shortcuts: "捷徑 --remote-debugging-port=0: 本次新補齊 {patched} 個，已就緒 {already} 個{shadowPart}{skippedPart}。",
        shadow_part: "（含 {count} 個 XDG 影子覆寫，零 root 權限，解除安裝自動復原）",
        skipped_part: "，權限不足略過 {count} 個（系統目錄需管理員權限）",
        registry_warn: "提示: 未能自動寫入 ~/.gemini/config/config.json（目標可能為符號連結或唯讀），請確認 plugins[\"obsidian-prism\"].enabled 為 true。",
        shortcuts_err: "捷徑維護提示（非致命）: {error}",
        launcher_linux: "Linux 無損桌面啟動器已就緒: {path}（可從應用程式選單一鍵帶參啟動，零修改 Antigravity 本體與 app.asar）。",
        launcher_mac: "macOS 無損啟動器已就緒: {path}（可拖進 Dock 一鍵帶參啟動，零修改 Antigravity.app 本體）。",
        launcher_err: "{os} 無損啟動器提示（非致命）: {error}",
        thought_off: "提示: 思考過程翻譯預設為關閉狀態 (off, 0 B 注入)，請開啟 Antigravity「設定 -> 外觀 -> Obsidian Prism」手動啟用「機器翻譯」或「AI 串流轉譯」。",
        thought_on: "思考過程翻譯目前模式: {mode}（若翻譯異常，可在設定卡片點擊「一鍵診斷」排查）。",
        bare_warn: "重要提醒: 偵測到目前 Antigravity 為無除錯埠裸啟實例，請關閉並透過已修補的捷徑或啟動器重新開啟 Antigravity 一次即可自動啟用！",
        healthy: "目前未偵測到裸啟衝突；隨時可執行 `node tools/install-plugin.cjs --status` 複核外掛狀態。",
    };
    const EN: SummaryDict = SummaryDict {
        header: "================ Obsidian Prism Self-Check Summary ================",
        prefix: "[EN] ",
        plugin_dir: "Plugin Dir: {dir}",
        status_line: "Daemon: {daemon} | Attached Windows: {attached} | ThoughtTranslator: {thought} | Wallpaper(Ch7): {wallpaper} | Watcher: {watcher}",
        daemon_running: "alive (PID {pid})",
        daemon_stopped: "stopped",
        ready: "ready",
        missing: "missing",
        watcher_installed: "installed",
        watcher_not_installed: "not-installed",
        shortcuts: "Shortcuts --remote-debugging-port=0: patched {patched}, already ready {already}{shadowPart}{skippedPart}.",
        shadow_part: " (including {count} user-level XDG shadow override(s), rootless, reverted on uninstall)",
        skipped_part: ", skipped {count} due to permissions (system directory or security policy)",
        registry_warn: "Note: Could not update ~/.gemini/config/config.json automatically (symlink or read-only). Ensure plugins[\"obsidian-prism\"].enabled is true.",
        shortcuts_err: "Shortcut maintenance note (non-fatal): {error}",
        launcher_linux: "Linux lossless launcher ready: {path} (1-click XDG launch without modifying Antigravity or app.asar).",
        launcher_mac: "macOS lossless launcher ready: {path} (pin to Dock for 1-click launch without modifying Antigravity.app).",
        launcher_err: "{os} launcher note (non-fatal): {error}",
        thought_off: "Note: Thought Translator is OFF by default (0 B injected). Enable Machine or AI streaming mode in Settings -> Appearance -> Obsidian Prism.",
        thought_on: "Thought Translator mode: {mode} (use the 1-click Diagnose bar in Settings if translation fails).",
        bare_warn: "Action Required: Antigravity is currently running bare without --remote-debugging-port=0 (common after an in-app update). Close and relaunch Antigravity once via a patched shortcut or launcher to activate.",
        healthy: "Status healthy. Run `node tools/install-plugin.cjs --status` anytime to verify.",
    };
    const JA: SummaryDict = SummaryDict {
        header: "================ Obsidian Prism インストール自己診断サマリー ================",
        prefix: "[JA] ",
        plugin_dir: "プラグインディレクトリ: {dir}",
        status_line: "デーモン: {daemon} | 接続ウィンドウ: {attached} | 思考翻訳: {thought} | 壁紙(Ch7): {wallpaper} | Watcher: {watcher}",
        daemon_running: "稼働中 (PID {pid})",
        daemon_stopped: "停止",
        ready: "準備完了",
        missing: "欠落",
        watcher_installed: "インストール済み",
        watcher_not_installed: "未インストール",
        shortcuts: "ショートカット --remote-debugging-port=0: 新規適用 {patched} 件、設定済み {already} 件{shadowPart}{skippedPart}。",
        shadow_part: "（XDG シャドウ上書き {count} 件を含む・root 不要・アンインストール時自動復元）",
        skipped_part: "、権限不足で {count} 件スキップ",
        registry_warn: "注意: ~/.gemini/config/config.json を自動更新できませんでした。plugins[\"obsidian-prism\"].enabled が true か確認してください。",
        shortcuts_err: "ショートカット保守メモ（非致命的）: {error}",
        launcher_linux: "Linux 無損失デスクトップランチャー準備完了: {path}（app.asar 無改変）。",
        launcher_mac: "macOS 無損失ランチャー準備完了: {path}（Dock に固定してワンクリック起動可）。",
        launcher_err: "{os} ランチャーメモ（非致命的）: {error}",
        thought_off: "補足: 思考プロセス翻訳は既定でオフ (0 B) です。設定 -> 外観 -> Obsidian Prism から有効化できます。",
        thought_on: "思考プロセス翻訳モード: {mode}（問題時は設定のワンクリック診断をご利用ください）。",
        bare_warn: "要対応: Antigravity が --remote-debugging-port=0 なしで起動中です。一度終了し、修正済みショートカットまたはランチャーから再起動してください。",
        healthy: "正常です。`node tools/install-plugin.cjs --status` でいつでも状態を確認できます。",
    };
    const KO: SummaryDict = SummaryDict {
        header: "================ Obsidian Prism 설치 자가 점검 요약 ================",
        prefix: "[KO] ",
        plugin_dir: "플러그인 디렉터리: {dir}",
        status_line: "데몬: {daemon} | 연결된 창: {attached} | 사고 번역: {thought} | 배경화면(Ch7): {wallpaper} | Watcher: {watcher}",
        daemon_running: "실행 중 (PID {pid})",
        daemon_stopped: "중지됨",
        ready: "준비됨",
        missing: "누락됨",
        watcher_installed: "설치됨",
        watcher_not_installed: "미설치",
        shortcuts: "바로 가기 --remote-debugging-port=0: 새로 패치 {patched}개, 이미 준비됨 {already}개{shadowPart}{skippedPart}.",
        shadow_part: " (XDG 사용자 섀도 오버라이드 {count}개 포함, 제거 시 자동 복원)",
        skipped_part: ", 권한 부족으로 {count}개 건너뜀",
        registry_warn: "참고: ~/.gemini/config/config.json을 자동으로 업데이트할 수 없습니다. plugins[\"obsidian-prism\"].enabled가 true인지 확인하세요.",
        shortcuts_err: "바로 가기 유지 관리 참고(비치명적): {error}",
        launcher_linux: "Linux 무손실 데스크톱 런처 준비 완료: {path} (app.asar 수정 없음).",
        launcher_mac: "macOS 무손실 런처 준비 완료: {path} (Dock에 고정해 원클릭 실행 가능).",
        launcher_err: "{os} 런처 참고(비치명적): {error}",
        thought_off: "참고: 사고 과정 번역은 기본값으로 꺼져 있습니다 (0 B). 설정 -> 모양 -> Obsidian Prism에서 활성화하세요.",
        thought_on: "사고 과정 번역 모드: {mode} (문제 발생 시 설정에서 원클릭 진단을 사용하세요).",
        bare_warn: "조치 필요: Antigravity가 --remote-debugging-port=0 없이 실행 중입니다. 종료 후 패치된 바로 가기나 런처로 한 번 다시 실행하세요.",
        healthy: "상태가 정상입니다. 언제든 `node tools/install-plugin.cjs --status`로 확인할 수 있습니다.",
    };
    const ES: SummaryDict = SummaryDict {
        header: "================ Resumen de autocomprobación de Obsidian Prism ================",
        prefix: "[ES] ",
        plugin_dir: "Directorio del complemento: {dir}",
        status_line: "Demonio: {daemon} | Ventanas conectadas: {attached} | Traductor: {thought} | Fondo(Ch7): {wallpaper} | Watcher: {watcher}",
        daemon_running: "activo (PID {pid})",
        daemon_stopped: "detenido",
        ready: "listo",
        missing: "ausente",
        watcher_installed: "instalado",
        watcher_not_installed: "no instalado",
        shortcuts: "Accesos directos --remote-debugging-port=0: parcheados {patched}, ya listos {already}{shadowPart}{skippedPart}.",
        shadow_part: " (incluye {count} anulación(es) XDG de usuario, sin root, revertida al desinstalar)",
        skipped_part: ", {count} omitido(s) por permisos",
        registry_warn: "Nota: No se pudo actualizar ~/.gemini/config/config.json automáticamente. Verifica que plugins[\"obsidian-prism\"].enabled sea true.",
        shortcuts_err: "Aviso de accesos directos (no crítico): {error}",
        launcher_linux: "Lanzador sin pérdida para Linux listo: {path} (sin modificar Antigravity ni app.asar).",
        launcher_mac: "Lanzador sin pérdida para macOS listo: {path} (fíjalo en el Dock para iniciar en 1 clic).",
        launcher_err: "Aviso del lanzador de {os} (no crítico): {error}",
        thought_off: "Nota: El traductor de pensamientos está desactivado por defecto (0 B). Actívalo en Ajustes -> Apariencia -> Obsidian Prism.",
        thought_on: "Modo del traductor de pensamientos: {mode} (usa Diagnóstico en 1 clic en Ajustes si falla).",
        bare_warn: "Acción requerida: Antigravity se ejecuta sin --remote-debugging-port=0. Ciérralo y ábrelo una vez desde un acceso directo o lanzador parcheado.",
        healthy: "Estado correcto. Ejecuta `node tools/install-plugin.cjs --status` cuando quieras verificar.",
    };
    const FR: SummaryDict = SummaryDict {
        header: "================ Résumé d’autodiagnostic Obsidian Prism ================",
        prefix: "[FR] ",
        plugin_dir: "Dossier du plugin : {dir}",
        status_line: "Démon : {daemon} | Fenêtres attachées : {attached} | Traducteur : {thought} | Fond(Ch7) : {wallpaper} | Watcher : {watcher}",
        daemon_running: "actif (PID {pid})",
        daemon_stopped: "arrêté",
        ready: "prêt",
        missing: "manquant",
        watcher_installed: "installé",
        watcher_not_installed: "non installé",
        shortcuts: "Raccourcis --remote-debugging-port=0 : {patched} corrigé(s), {already} déjà prêt(s){shadowPart}{skippedPart}.",
        shadow_part: " (dont {count} surcharge(s) XDG utilisateur, sans root, annulée(s) à la désinstallation)",
        skipped_part: ", {count} ignoré(s) faute de permissions",
        registry_warn: "Note : Impossible de mettre à jour ~/.gemini/config/config.json automatiquement. Vérifiez que plugins[\"obsidian-prism\"].enabled vaut true.",
        shortcuts_err: "Note raccourcis (non bloquant) : {error}",
        launcher_linux: "Lanceur Linux sans perte prêt : {path} (sans modifier Antigravity ni app.asar).",
        launcher_mac: "Lanceur macOS sans perte prêt : {path} (épinglez-le dans le Dock pour un lancement en 1 clic).",
        launcher_err: "Note lanceur {os} (non bloquant) : {error}",
        thought_off: "Note : La traduction des réflexions est désactivée par défaut (0 B). Activez-la dans Paramètres -> Apparence -> Obsidian Prism.",
        thought_on: "Mode de traduction des réflexions : {mode} (utilisez le diagnostic en 1 clic dans les Paramètres si besoin).",
        bare_warn: "Action requise : Antigravity tourne sans --remote-debugging-port=0. Fermez-le puis relancez-le une fois via un raccourci ou lanceur corrigé.",
        healthy: "Statut sain. Exécutez `node tools/install-plugin.cjs --status` à tout moment pour vérifier.",
    };
    const DE: SummaryDict = SummaryDict {
        header: "================ Obsidian Prism Selbsttest-Zusammenfassung ================",
        prefix: "[DE] ",
        plugin_dir: "Plugin-Verzeichnis: {dir}",
        status_line: "Daemon: {daemon} | Verbundene Fenster: {attached} | Übersetzer: {thought} | Hintergrund(Ch7): {wallpaper} | Watcher: {watcher}",
        daemon_running: "aktiv (PID {pid})",
        daemon_stopped: "gestoppt",
        ready: "bereit",
        missing: "fehlt",
        watcher_installed: "installiert",
        watcher_not_installed: "nicht installiert",
        shortcuts: "Verknüpfungen --remote-debugging-port=0: {patched} ergänzt, {already} bereits bereit{shadowPart}{skippedPart}.",
        shadow_part: " (inkl. {count} XDG-Benutzer-Override(s), ohne Root, bei Deinstallation rückgängig)",
        skipped_part: ", {count} wegen fehlender Rechte übersprungen",
        registry_warn: "Hinweis: ~/.gemini/config/config.json konnte nicht automatisch aktualisiert werden. Prüfe, ob plugins[\"obsidian-prism\"].enabled auf true steht.",
        shortcuts_err: "Verknüpfungshinweis (nicht kritisch): {error}",
        launcher_linux: "Verlustfreier Linux-Starter bereit: {path} (ohne Änderung an Antigravity oder app.asar).",
        launcher_mac: "Verlustfreier macOS-Starter bereit: {path} (für 1-Klick-Start ins Dock ziehen).",
        launcher_err: "{os}-Starter-Hinweis (nicht kritisch): {error}",
        thought_off: "Hinweis: Die Gedankenübersetzung ist standardmäßig aus (0 B). Aktiviere sie unter Einstellungen -> Erscheinungsbild -> Obsidian Prism.",
        thought_on: "Gedankenübersetzungsmodus: {mode} (bei Problemen 1-Klick-Diagnose in den Einstellungen nutzen).",
        bare_warn: "Aktion erforderlich: Antigravity läuft ohne --remote-debugging-port=0. Schließe es und starte es einmal über eine aktualisierte Verknüpfung neu.",
        healthy: "Status in Ordnung. Mit `node tools/install-plugin.cjs --status` jederzeit erneut prüfbar.",
    };
    const TR: SummaryDict = SummaryDict {
        header: "================ Obsidian Prism Kurulum Özeti ================",
        prefix: "[TR] ",
        plugin_dir: "Eklenti Dizini: {dir}",
        status_line: "Arka Plan Hizmeti: {daemon} | Bağlı Pencere: {attached} | Çevirmen: {thought} | Duvar Kağıdı(Ch7): {wallpaper} | Watcher: {watcher}",
        daemon_running: "çalışıyor (PID {pid})",
        daemon_stopped: "durdu",
        ready: "hazır",
        missing: "eksik",
        watcher_installed: "kurulu",
        watcher_not_installed: "kurulu değil",
        shortcuts: "Kısayollar --remote-debugging-port=0: {patched} güncellendi, {already} zaten hazır{shadowPart}{skippedPart}.",
        shadow_part: " ({count} kullanıcı düzeyi XDG gölge geçersiz kırma dahil, root gerekmez, kaldırmada geri alınır)",
        skipped_part: ", izin nedeniyle {count} atlandı",
        registry_warn: "Not: ~/.gemini/config/config.json otomatik güncellenemedi. plugins[\"obsidian-prism\"].enabled değerinin true olduğundan emin olun.",
        shortcuts_err: "Kısayol bakım notu (kritik değil): {error}",
        launcher_linux: "Linux kayıpsız masaüstü başlatıcı hazır: {path} (Antigravity ve app.asar değiştirilmez).",
        launcher_mac: "macOS kayıpsız başlatıcı hazır: {path} (tek tıkla başlatma için Dock’a sabitleyin).",
        launcher_err: "{os} başlatıcı notu (kritik değil): {error}",
        thought_off: "Not: Düşünce Çevirmeni varsayılan olarak kapalıdır (0 B). Ayarlar -> Görünüm -> Obsidian Prism bölümünden etkinleştirin.",
        thought_on: "Düşünce Çevirmeni modu: {mode} (sorun olursa Ayarlar’daki tek tıkla tanılama aracını kullanın).",
        bare_warn: "Eylem Gerekli: Antigravity şu anda --remote-debugging-port=0 olmadan çalışıyor. Uygulamayı kapatıp yamalı kısayol veya başlatıcıdan bir kez yeniden açın.",
        healthy: "Durum sağlıklı. İstediğiniz zaman `node tools/install-plugin.cjs --status` ile doğrulayabilirsiniz.",
    };
    match lang {
        "zh-CN" => &ZH_CN,
        "zh-TW" => &ZH_TW,
        "ja" => &JA,
        "ko" => &KO,
        "es" => &ES,
        "fr" => &FR,
        "de" => &DE,
        "tr" => &TR,
        _ => &EN,
    }
}

struct SummaryCtx {
    target_dir: Value,
    daemon_alive: bool,
    daemon_pid: Value,
    patched_count: usize,
    already_set_count: usize,
    skipped_count: usize,
    shadow_count: usize,
    attached_count: usize,
    has_thought_translator: bool,
    has_wallpaper_channel: bool,
    watcher_installed: bool,
    thought_mode: Value,
    is_linux_launcher: bool,
    launcher_created: bool,
    launcher_path: Value,
    launcher_error: Value,
    shortcuts_error: Value,
    registry_synced_false: bool,
    needs_relaunch: bool,
}

fn build_locale_summary_lines(lang: &str, ctx: &SummaryCtx, include_prefix: bool) -> Vec<String> {
    let d = summary_dict(lang);
    let p = if include_prefix { d.prefix } else { "" };

    let daemon_text = if ctx.daemon_alive {
        format_template_str(
            d.daemon_running,
            &serde_json::json!({ "pid": ctx.daemon_pid }),
        )
    } else {
        d.daemon_stopped.to_string()
    };
    let shadow_part = if ctx.shadow_count > 0 {
        format_template_str(
            d.shadow_part,
            &serde_json::json!({ "count": ctx.shadow_count }),
        )
    } else {
        String::new()
    };
    let skipped_part = if ctx.skipped_count > 0 {
        format_template_str(
            d.skipped_part,
            &serde_json::json!({ "count": ctx.skipped_count }),
        )
    } else {
        String::new()
    };

    let mut lines = vec![
        format!(
            "{p}{}",
            format_template_str(d.plugin_dir, &serde_json::json!({ "dir": ctx.target_dir }))
        ),
        format!(
            "{p}{}",
            format_template_str(
                d.status_line,
                &serde_json::json!({
                    "daemon": daemon_text,
                    "attached": ctx.attached_count,
                    "thought": if ctx.has_thought_translator { d.ready } else { d.missing },
                    "wallpaper": if ctx.has_wallpaper_channel { d.ready } else { d.missing },
                    "watcher": if ctx.watcher_installed { d.watcher_installed } else { d.watcher_not_installed },
                })
            )
        ),
        format!(
            "{p}{}",
            format_template_str(
                d.shortcuts,
                &serde_json::json!({
                    "patched": ctx.patched_count,
                    "already": ctx.already_set_count,
                    "shadowPart": shadow_part,
                    "skippedPart": skipped_part,
                })
            )
        ),
    ];

    if ctx.registry_synced_false {
        lines.push(format!("{p}{}", d.registry_warn));
    }
    if is_js_truthy(&ctx.shortcuts_error) {
        lines.push(format!(
            "{p}{}",
            format_template_str(
                d.shortcuts_err,
                &serde_json::json!({ "error": ctx.shortcuts_error })
            )
        ));
    }
    if ctx.launcher_created && is_js_truthy(&ctx.launcher_path) {
        let tmpl = if ctx.is_linux_launcher {
            d.launcher_linux
        } else {
            d.launcher_mac
        };
        lines.push(format!(
            "{p}{}",
            format_template_str(tmpl, &serde_json::json!({ "path": ctx.launcher_path }))
        ));
    }
    if is_js_truthy(&ctx.launcher_error) {
        lines.push(format!(
            "{p}{}",
            format_template_str(
                d.launcher_err,
                &serde_json::json!({
                    "os": if ctx.is_linux_launcher { "Linux" } else { "macOS" },
                    "error": ctx.launcher_error,
                })
            )
        ));
    }
    let thought_line = if ctx.thought_mode == Value::String("off".to_string()) {
        d.thought_off.to_string()
    } else {
        format_template_str(
            d.thought_on,
            &serde_json::json!({ "mode": ctx.thought_mode }),
        )
    };
    lines.push(format!("{p}{thought_line}"));
    lines.push(format!(
        "{p}{}",
        if ctx.needs_relaunch {
            d.bare_warn
        } else {
            d.healthy
        }
    ));
    lines
}

/// Port of `formatInstallSelfCheckSummaryLocalized` (`src/utils/install-summary-i18n.cjs:270`).
pub fn format_install_self_check_summary_localized(
    res: Value,
    opts: Value,
) -> Result<Value, String> {
    let res_map = res.as_object();
    let opts_map = opts.as_object();
    let sc = res_map
        .and_then(|m| m.get("selfCheck"))
        .and_then(|v| v.as_object());

    let daemon_obj = res_map
        .and_then(|m| m.get("daemon"))
        .and_then(|v| v.as_object());
    let shortcuts_obj = res_map
        .and_then(|m| m.get("shortcuts"))
        .and_then(|v| v.as_object());
    let live_obj = res_map
        .and_then(|m| m.get("live"))
        .and_then(|v| v.as_object());
    let launcher_obj = res_map
        .and_then(|m| m.get("launcher"))
        .and_then(|v| v.as_object());

    let or_falsy = |v: Option<&Value>, fallback: Value| -> Value {
        match v {
            Some(val) if is_js_truthy(val) => val.clone(),
            _ => fallback,
        }
    };

    let target_dir = or_falsy(
        res_map.and_then(|m| m.get("targetDir")),
        or_falsy(
            opts_map.and_then(|m| m.get("defaultTargetDir")),
            Value::String(String::new()),
        ),
    );
    let daemon_alive = daemon_obj
        .and_then(|d| d.get("pidVerified"))
        .is_some_and(is_js_truthy)
        || daemon_obj
            .and_then(|d| d.get("started"))
            .is_some_and(is_js_truthy);
    let daemon_pid = or_falsy(
        daemon_obj.and_then(|d| d.get("pid")),
        Value::String("?".to_string()),
    );
    let arr_len = |obj: Option<&serde_json::Map<String, Value>>, key: &str| -> usize {
        obj.and_then(|o| o.get(key))
            .and_then(|v| v.as_array())
            .map_or(0, Vec::len)
    };
    let thought_mode = or_falsy(
        sc.and_then(|s| s.get("thoughtTranslateMode")),
        Value::String("off".to_string()),
    );
    let launcher_path = or_falsy(
        launcher_obj.and_then(|l| l.get("desktopPath")),
        or_falsy(launcher_obj.and_then(|l| l.get("appPath")), Value::Null),
    );
    let ctx = SummaryCtx {
        target_dir,
        daemon_alive,
        daemon_pid,
        patched_count: arr_len(shortcuts_obj, "patched"),
        already_set_count: arr_len(shortcuts_obj, "alreadySet"),
        skipped_count: arr_len(shortcuts_obj, "skipped"),
        shadow_count: arr_len(shortcuts_obj, "shadowCreated"),
        attached_count: arr_len(live_obj, "attachedPages"),
        has_thought_translator: sc
            .and_then(|s| s.get("hasThoughtTranslator"))
            .is_some_and(is_js_truthy),
        has_wallpaper_channel: sc
            .and_then(|s| s.get("hasWallpaperChannel"))
            .is_some_and(is_js_truthy),
        watcher_installed: sc
            .and_then(|s| s.get("watcherInstalled"))
            .is_some_and(is_js_truthy),
        thought_mode,
        is_linux_launcher: launcher_obj
            .and_then(|l| l.get("desktopPath"))
            .is_some_and(is_js_truthy),
        launcher_created: launcher_obj
            .and_then(|l| l.get("created"))
            .is_some_and(is_js_truthy),
        launcher_path,
        launcher_error: or_falsy(
            launcher_obj.and_then(|l| l.get("error")),
            Value::String(String::new()),
        ),
        shortcuts_error: or_falsy(
            shortcuts_obj.and_then(|s| s.get("error")),
            Value::String(String::new()),
        ),
        registry_synced_false: res_map.and_then(|m| m.get("registrySynced"))
            == Some(&Value::Bool(false)),
        needs_relaunch: sc
            .and_then(|s| s.get("bareAntigravityRunning"))
            .is_some_and(is_js_truthy)
            || sc
                .and_then(|s| s.get("needsHostRelaunch"))
                .is_some_and(is_js_truthy),
    };

    let custom_env = opts_map
        .and_then(|m| m.get("env"))
        .and_then(is_plain_object);
    let non_empty_trimmed = |v: Option<&Value>| -> Option<String> {
        let s = v.and_then(as_plain_string)?;
        let t = s.trim();
        if t.is_empty() {
            None
        } else {
            Some(t.to_string())
        }
    };
    let explicit_lang = non_empty_trimmed(opts_map.and_then(|m| m.get("lang")))
        .or_else(|| non_empty_trimmed(opts_map.and_then(|m| m.get("locale"))))
        .or_else(|| non_empty_trimmed(res_map.and_then(|m| m.get("lang"))))
        .or_else(|| {
            if let Some(env) = custom_env {
                non_empty_trimmed(env.get("AG_PRISM_LANG"))
            } else {
                std::env::var("AG_PRISM_LANG")
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            }
        })
        .unwrap_or_default();

    let has_explicit_env = custom_env.is_some();
    let auto_locale = opts_map
        .and_then(|m| m.get("autoLocale"))
        .is_some_and(is_js_truthy);
    let should_single = !explicit_lang.is_empty() || auto_locale || has_explicit_env;

    if should_single {
        let mut sys_opts = serde_json::Map::new();
        if let Some(env) = custom_env {
            sys_opts.insert("env".to_string(), Value::Object(env.clone()));
        }
        if let Some(sl) = opts_map.and_then(|m| m.get("systemLocale")) {
            sys_opts.insert("systemLocale".to_string(), sl.clone());
        }
        let lang = if !explicit_lang.is_empty() {
            sys_opts.insert("lang".to_string(), Value::String(explicit_lang));
            resolve_service_locale_impl(&Value::Object(sys_opts), &Value::String("en".into()))
        } else {
            sys_opts.insert("fallback".to_string(), Value::String("en".into()));
            detect_system_service_locale_impl(&Value::Object(sys_opts))
        };
        let d = summary_dict(&lang);
        let mut out = vec![String::new(), d.header.to_string()];
        out.extend(build_locale_summary_lines(&lang, &ctx, false));
        out.push(
            "=================================================================================="
                .to_string(),
        );
        return Ok(Value::String(out.join("\n")));
    }

    let mut out = vec![
        String::new(),
        "================ Obsidian Prism 安装自检摘要 / Self-Check Summary ================"
            .to_string(),
    ];
    out.extend(build_locale_summary_lines("zh-CN", &ctx, true));
    out.extend(build_locale_summary_lines("en", &ctx, true));
    out.push(
        "=================================================================================="
            .to_string(),
    );
    Ok(Value::String(out.join("\n")))
}

// ---------------------------------------------------------------------------
// Ported `service-messages-storage.cjs` & `sync-manifest.cjs`
// ---------------------------------------------------------------------------

/// Port of `sanitizeBatchEchoText` (`src/utils/service-messages-storage.cjs:228`).
pub fn sanitize_batch_echo_text(text: Value) -> Result<Value, String> {
    let raw = js_or_empty_string(&text);
    let mut collapsed = String::with_capacity(raw.len());
    let mut prev_newline = false;
    for ch in raw.chars() {
        if ch == '\r' || ch == '\n' {
            if !prev_newline {
                collapsed.push(' ');
                prev_newline = true;
            }
        } else {
            prev_newline = false;
            if !matches!(ch, '&' | '|' | '<' | '>' | '^' | '%' | '!' | '"') {
                collapsed.push(ch);
            }
        }
    }
    Ok(Value::String(collapsed))
}

// `normalizeComparePath` is kept in JS (`cwd`-dependent in differential tempdirs).

/// Port of `isPathInsideRoot` (`src/utils/sync-manifest.cjs:18`).
pub fn is_path_inside_root(
    root_dir: Value,
    candidate_path: Value,
    allow_equal: Value,
) -> Result<Value, String> {
    let Some(root_str) = as_plain_string(&root_dir) else {
        return Err(format!(
            "TypeError: The \"from\" argument must be of type string. Received {}",
            js_type_desc(&root_dir)
        ));
    };
    let Some(cand_str) = as_plain_string(&candidate_path) else {
        return Err(format!(
            "TypeError: The \"to\" argument must be of type string. Received {}",
            js_type_desc(&candidate_path)
        ));
    };
    let allow = if crate::js::is_undefined(&allow_equal) {
        false
    } else {
        is_js_truthy(&allow_equal)
    };
    let rel = path_relative_native(&root_str, &cand_str);
    if rel.is_empty() {
        return Ok(Value::Bool(allow));
    }
    Ok(Value::Bool(
        !rel.starts_with("..") && !is_path_absolute_native(&rel),
    ))
}

fn posix_normalize_no_leading(core: &str) -> String {
    let segs: Vec<&str> = core.split('/').collect();
    let stack = normalize_segments(&segs, true);
    if stack.is_empty() {
        ".".to_string()
    } else {
        stack.join("/")
    }
}

fn is_safe_managed_rel_path_impl(rel_path: &Value, allow_trailing: bool) -> bool {
    let Some(s) = as_plain_string(rel_path) else {
        return false;
    };
    if s.is_empty() || s.trim() != s {
        return false;
    }
    if s.contains(['\0', '\r', '\n']) {
        return false;
    }
    let unified = s.replace('\\', "/");
    if unified.starts_with('/') || unified.contains(':') {
        return false;
    }
    let has_trailing = unified.ends_with('/');
    if has_trailing && !allow_trailing {
        return false;
    }
    let core = if has_trailing {
        &unified[..unified.len() - 1]
    } else {
        unified.as_str()
    };
    if core.is_empty() || core.ends_with('/') {
        return false;
    }
    for seg in core.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            return false;
        }
    }
    let normalized = posix_normalize_no_leading(core);
    normalized == core && !normalized.starts_with("../") && !normalized.starts_with('/')
}

/// Port of `isSafeManagedRelPath` (`src/utils/sync-manifest.cjs:24`).
pub fn is_safe_managed_rel_path(rel_path: Value, arg1: Value) -> Result<Value, String> {
    if arg1.is_null() {
        return Err(
            "TypeError: Cannot read properties of null (reading 'allowTrailingSlash')".into(),
        );
    }
    let allow_trailing = if crate::js::is_undefined(&arg1) {
        false
    } else {
        arg1.as_object()
            .and_then(|o| o.get("allowTrailingSlash"))
            .is_some_and(is_js_truthy)
    };
    Ok(Value::Bool(is_safe_managed_rel_path_impl(
        &rel_path,
        allow_trailing,
    )))
}

fn should_exclude_sync_rel_path_impl(rel_path: &Value) -> bool {
    let Some(s) = as_plain_string(rel_path) else {
        return true;
    };
    if s.trim().is_empty() {
        return true;
    }
    let norm = s.replace('\\', "/").trim_matches('/').to_lowercase();
    if norm.is_empty() {
        return true;
    }
    if norm == "assets/screenshots" || norm.starts_with("assets/screenshots/") {
        return true;
    }
    for seg in norm.split('/') {
        if seg.is_empty() {
            continue;
        }
        if matches!(
            seg,
            ".ds_store" | "__pycache__" | ".daemon.pid" | ".watch.pid" | ".watch.lock"
        ) {
            return true;
        }
        if seg.ends_with(".log") || seg.ends_with(".tmp") {
            return true;
        }
        if let Some(pos) = seg.rfind(".tmp.") {
            let suffix = &seg[pos + 5..];
            if !suffix.is_empty()
                && suffix
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
            {
                return true;
            }
        }
        if seg.starts_with(".staging-") || seg.starts_with(".rollback-") {
            return true;
        }
    }
    false
}

/// Port of `shouldExcludeSyncRelPath` (`src/utils/sync-manifest.cjs:40`).
pub fn should_exclude_sync_rel_path(rel_path: Value) -> Result<Value, String> {
    Ok(Value::Bool(should_exclude_sync_rel_path_impl(&rel_path)))
}

fn has_hidden_path_segment_impl(rel_path: &Value) -> bool {
    let raw = js_or_empty_string(rel_path);
    raw.split('/').any(|seg| seg.starts_with('.'))
}

/// Port of `hasHiddenPathSegment` (`src/utils/sync-manifest.cjs:56`).
pub fn has_hidden_path_segment(rel_path: Value) -> Result<Value, String> {
    Ok(Value::Bool(has_hidden_path_segment_impl(&rel_path)))
}

/// Port of `normalizeSyncSubdirs` (`src/utils/sync-manifest.cjs:67`).
pub fn normalize_sync_subdirs(raw_subdirs: Value, opts: Value) -> Result<Value, String> {
    let default_fallback = vec![
        Value::String("assets".into()),
        Value::String("src".into()),
        Value::String("vendor".into()),
        Value::String("sidecars".into()),
    ];
    let fallback: Vec<Value> = opts
        .as_object()
        .and_then(|o| o.get("fallback"))
        .and_then(|v| v.as_array())
        .filter(|a| !a.is_empty())
        .cloned()
        .unwrap_or(default_fallback);

    let Some(items) = raw_subdirs.as_array() else {
        return Ok(Value::Array(fallback));
    };
    if items.is_empty() {
        return Ok(Value::Array(fallback));
    }

    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for item in items {
        let Some(s) = as_plain_string(item) else {
            continue;
        };
        if s.contains('\\') || s.trim() != s {
            continue;
        }
        let clean = s.trim_end_matches('/');
        if clean.is_empty() || !is_safe_managed_rel_path_impl(&Value::String(clean.into()), false) {
            continue;
        }
        if clean.split('/').any(|seg| seg.starts_with('.')) {
            continue;
        }
        if should_exclude_sync_rel_path_impl(&Value::String(clean.into())) {
            continue;
        }
        let key = clean.to_lowercase();
        if !seen.insert(key) {
            continue;
        }
        out.push(Value::String(clean.to_string()));
    }
    Ok(Value::Array(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn hashes_match_node() {
        assert_eq!(
            sha256_text(json!("abc")).unwrap(),
            json!("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
        );
        assert_eq!(compute_hash(json!("x")).unwrap(), json!("1y7mkjr"));
        assert_eq!(compute_hash(json!({})).unwrap(), json!("ztntfp"));
    }

    #[test]
    fn locale_and_sync_manifest_work() {
        assert_eq!(
            normalize_service_locale(json!("zh_Hant_TW.UTF-8"), json!("en")).unwrap(),
            json!("zh-TW")
        );
        assert_eq!(
            sanitize_batch_echo_text(json!("hi&echo|test\r\nnext")).unwrap(),
            json!("hiechotest next")
        );
        assert_eq!(
            normalize_sync_subdirs(
                json!(["src/", "src", "../bad", ".git", "vendor"]),
                json!(null)
            )
            .unwrap(),
            json!(["src", "vendor"])
        );
    }
}
