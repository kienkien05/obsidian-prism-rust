//! JS bindings for `src/security/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `parseIpv4Octets`.
#[napi(js_name = "parseIpv4Octets")]
pub fn parse_ipv4_octets(raw: String) -> napi::Result<String> {
    run(move || {
        let raw = crate::js::from_json(&raw)?;
        let out = port::parse_ipv4_octets(raw)?;
        crate::js::to_json(&out)
    })
}

/// `isBlockedCloudOrUnspecifiedIpv4`.
#[napi(js_name = "isBlockedCloudOrUnspecifiedIpv4")]
pub fn is_blocked_cloud_or_unspecified_ipv4(
    a: String,
    b: String,
    c: String,
    d: String,
) -> napi::Result<String> {
    run(move || {
        let a = crate::js::from_json(&a)?;
        let b = crate::js::from_json(&b)?;
        let c = crate::js::from_json(&c)?;
        let d = crate::js::from_json(&d)?;
        let out = port::is_blocked_cloud_or_unspecified_ipv4(a, b, c, d)?;
        crate::js::to_json(&out)
    })
}

/// `isPrivateOrLoopbackIpv4`.
#[napi(js_name = "isPrivateOrLoopbackIpv4")]
pub fn is_private_or_loopback_ipv4(
    a: String,
    b: String,
    c: String,
    d: String,
) -> napi::Result<String> {
    run(move || {
        let a = crate::js::from_json(&a)?;
        let b = crate::js::from_json(&b)?;
        let c = crate::js::from_json(&c)?;
        let d = crate::js::from_json(&d)?;
        let out = port::is_private_or_loopback_ipv4(a, b, c, d)?;
        crate::js::to_json(&out)
    })
}

/// `parseIpv6Hextets`.
#[napi(js_name = "parseIpv6Hextets")]
pub fn parse_ipv6_hextets(raw: String) -> napi::Result<String> {
    run(move || {
        let raw = crate::js::from_json(&raw)?;
        let out = port::parse_ipv6_hextets(raw)?;
        crate::js::to_json(&out)
    })
}

/// `isExplicitLoopbackHost`.
#[napi(js_name = "isExplicitLoopbackHost")]
pub fn is_explicit_loopback_host(raw_host: String) -> napi::Result<String> {
    run(move || {
        let raw_host = crate::js::from_json(&raw_host)?;
        let out = port::is_explicit_loopback_host(raw_host)?;
        crate::js::to_json(&out)
    })
}

/// `isBlockedSsrfHost`.
#[napi(js_name = "isBlockedSsrfHost")]
pub fn is_blocked_ssrf_host(raw_host: String) -> napi::Result<String> {
    run(move || {
        let raw_host = crate::js::from_json(&raw_host)?;
        let out = port::is_blocked_ssrf_host(raw_host)?;
        crate::js::to_json(&out)
    })
}

/// `isPrivateOrReservedIp`.
#[napi(js_name = "isPrivateOrReservedIp")]
pub fn is_private_or_reserved_ip(raw_ip: String) -> napi::Result<String> {
    run(move || {
        let raw_ip = crate::js::from_json(&raw_ip)?;
        let out = port::is_private_or_reserved_ip(raw_ip)?;
        crate::js::to_json(&out)
    })
}

/// `resolveWindowsWatcherExePath`.
#[napi(js_name = "resolveWindowsWatcherExePath")]
pub fn resolve_windows_watcher_exe_path(opts: String) -> napi::Result<String> {
    run(move || {
        let opts = crate::js::from_json(&opts)?;
        let out = port::resolve_windows_watcher_exe_path(opts)?;
        crate::js::to_json(&out)
    })
}

/// `decodeBase64Utf8Path`.
#[napi(js_name = "decodeBase64Utf8Path")]
pub fn decode_base64_utf8_path(raw_stdout: String) -> napi::Result<String> {
    run(move || {
        let raw_stdout = crate::js::from_json(&raw_stdout)?;
        let out = port::decode_base64_utf8_path(raw_stdout)?;
        crate::js::to_json(&out)
    })
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| *w.borrow_mut() = Some((input, output, len)));
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

static S_PARSE_IPV4_OCTETS_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_IPV4_OCTETS_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseIpv4Octets` over the binary wire.
#[napi(js_name = "parseIpv4OctetsWire")]
pub fn parse_ipv4_octets_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw: Value = wire::read_value(r, &S_PARSE_IPV4_OCTETS_0)?;
        let out = &port::parse_ipv4_octets(raw)?;
        wire::write_value(w, out, &S_PARSE_IPV4_OCTETS_OUT)?;
        Ok(())
    })
}

static S_IS_BLOCKED_CLOUD_OR_UNSPECIFIED_IPV4_0: wire::Schema = wire::Schema::Dyn;
static S_IS_BLOCKED_CLOUD_OR_UNSPECIFIED_IPV4_1: wire::Schema = wire::Schema::Dyn;
static S_IS_BLOCKED_CLOUD_OR_UNSPECIFIED_IPV4_2: wire::Schema = wire::Schema::Dyn;
static S_IS_BLOCKED_CLOUD_OR_UNSPECIFIED_IPV4_3: wire::Schema = wire::Schema::Dyn;
static S_IS_BLOCKED_CLOUD_OR_UNSPECIFIED_IPV4_OUT: wire::Schema = wire::Schema::Dyn;

/// `isBlockedCloudOrUnspecifiedIpv4` over the binary wire.
#[napi(js_name = "isBlockedCloudOrUnspecifiedIpv4Wire")]
pub fn is_blocked_cloud_or_unspecified_ipv4_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let a: Value = wire::read_value(r, &S_IS_BLOCKED_CLOUD_OR_UNSPECIFIED_IPV4_0)?;
        let b: Value = wire::read_value(r, &S_IS_BLOCKED_CLOUD_OR_UNSPECIFIED_IPV4_1)?;
        let c: Value = wire::read_value(r, &S_IS_BLOCKED_CLOUD_OR_UNSPECIFIED_IPV4_2)?;
        let d: Value = wire::read_value(r, &S_IS_BLOCKED_CLOUD_OR_UNSPECIFIED_IPV4_3)?;
        let out = &port::is_blocked_cloud_or_unspecified_ipv4(a, b, c, d)?;
        wire::write_value(w, out, &S_IS_BLOCKED_CLOUD_OR_UNSPECIFIED_IPV4_OUT)?;
        Ok(())
    })
}

static S_IS_PRIVATE_OR_LOOPBACK_IPV4_0: wire::Schema = wire::Schema::Dyn;
static S_IS_PRIVATE_OR_LOOPBACK_IPV4_1: wire::Schema = wire::Schema::Dyn;
static S_IS_PRIVATE_OR_LOOPBACK_IPV4_2: wire::Schema = wire::Schema::Dyn;
static S_IS_PRIVATE_OR_LOOPBACK_IPV4_3: wire::Schema = wire::Schema::Dyn;
static S_IS_PRIVATE_OR_LOOPBACK_IPV4_OUT: wire::Schema = wire::Schema::Dyn;

/// `isPrivateOrLoopbackIpv4` over the binary wire.
#[napi(js_name = "isPrivateOrLoopbackIpv4Wire")]
pub fn is_private_or_loopback_ipv4_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let a: Value = wire::read_value(r, &S_IS_PRIVATE_OR_LOOPBACK_IPV4_0)?;
        let b: Value = wire::read_value(r, &S_IS_PRIVATE_OR_LOOPBACK_IPV4_1)?;
        let c: Value = wire::read_value(r, &S_IS_PRIVATE_OR_LOOPBACK_IPV4_2)?;
        let d: Value = wire::read_value(r, &S_IS_PRIVATE_OR_LOOPBACK_IPV4_3)?;
        let out = &port::is_private_or_loopback_ipv4(a, b, c, d)?;
        wire::write_value(w, out, &S_IS_PRIVATE_OR_LOOPBACK_IPV4_OUT)?;
        Ok(())
    })
}

static S_PARSE_IPV6_HEXTETS_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_IPV6_HEXTETS_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseIpv6Hextets` over the binary wire.
#[napi(js_name = "parseIpv6HextetsWire")]
pub fn parse_ipv6_hextets_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw: Value = wire::read_value(r, &S_PARSE_IPV6_HEXTETS_0)?;
        let out = &port::parse_ipv6_hextets(raw)?;
        wire::write_value(w, out, &S_PARSE_IPV6_HEXTETS_OUT)?;
        Ok(())
    })
}

static S_IS_EXPLICIT_LOOPBACK_HOST_0: wire::Schema = wire::Schema::Dyn;
static S_IS_EXPLICIT_LOOPBACK_HOST_OUT: wire::Schema = wire::Schema::Dyn;

/// `isExplicitLoopbackHost` over the binary wire.
#[napi(js_name = "isExplicitLoopbackHostWire")]
pub fn is_explicit_loopback_host_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_host: Value = wire::read_value(r, &S_IS_EXPLICIT_LOOPBACK_HOST_0)?;
        let out = &port::is_explicit_loopback_host(raw_host)?;
        wire::write_value(w, out, &S_IS_EXPLICIT_LOOPBACK_HOST_OUT)?;
        Ok(())
    })
}

static S_IS_BLOCKED_SSRF_HOST_0: wire::Schema = wire::Schema::Dyn;
static S_IS_BLOCKED_SSRF_HOST_OUT: wire::Schema = wire::Schema::Dyn;

/// `isBlockedSsrfHost` over the binary wire.
#[napi(js_name = "isBlockedSsrfHostWire")]
pub fn is_blocked_ssrf_host_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_host: Value = wire::read_value(r, &S_IS_BLOCKED_SSRF_HOST_0)?;
        let out = &port::is_blocked_ssrf_host(raw_host)?;
        wire::write_value(w, out, &S_IS_BLOCKED_SSRF_HOST_OUT)?;
        Ok(())
    })
}

static S_IS_PRIVATE_OR_RESERVED_IP_0: wire::Schema = wire::Schema::Dyn;
static S_IS_PRIVATE_OR_RESERVED_IP_OUT: wire::Schema = wire::Schema::Dyn;

/// `isPrivateOrReservedIp` over the binary wire.
#[napi(js_name = "isPrivateOrReservedIpWire")]
pub fn is_private_or_reserved_ip_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_ip: Value = wire::read_value(r, &S_IS_PRIVATE_OR_RESERVED_IP_0)?;
        let out = &port::is_private_or_reserved_ip(raw_ip)?;
        wire::write_value(w, out, &S_IS_PRIVATE_OR_RESERVED_IP_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_WINDOWS_WATCHER_EXE_PATH_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_WINDOWS_WATCHER_EXE_PATH_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveWindowsWatcherExePath` over the binary wire.
#[napi(js_name = "resolveWindowsWatcherExePathWire")]
pub fn resolve_windows_watcher_exe_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let opts: Value = wire::read_value(r, &S_RESOLVE_WINDOWS_WATCHER_EXE_PATH_0)?;
        let out = &port::resolve_windows_watcher_exe_path(opts)?;
        wire::write_value(w, out, &S_RESOLVE_WINDOWS_WATCHER_EXE_PATH_OUT)?;
        Ok(())
    })
}

static S_DECODE_BASE64_UTF8_PATH_0: wire::Schema = wire::Schema::Dyn;
static S_DECODE_BASE64_UTF8_PATH_OUT: wire::Schema = wire::Schema::Dyn;

/// `decodeBase64Utf8Path` over the binary wire.
#[napi(js_name = "decodeBase64Utf8PathWire")]
pub fn decode_base64_utf8_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_stdout: Value = wire::read_value(r, &S_DECODE_BASE64_UTF8_PATH_0)?;
        let out = &port::decode_base64_utf8_path(raw_stdout)?;
        wire::write_value(w, out, &S_DECODE_BASE64_UTF8_PATH_OUT)?;
        Ok(())
    })
}
