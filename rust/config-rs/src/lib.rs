//! JS bindings for `src/config/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `normalizeMascotConfigValue`.
#[napi(js_name = "normalizeMascotConfigValue")]
pub fn normalize_mascot_config_value(raw: String) -> napi::Result<String> {
    run(move || {
        let raw = crate::js::from_json(&raw)?;
        let out = port::normalize_mascot_config_value(raw)?;
        crate::js::to_json(&out)
    })
}

/// `validateConfigEntry`.
#[napi(js_name = "validateConfigEntry")]
pub fn validate_config_entry(key: String, value: String) -> napi::Result<String> {
    run(move || {
        let key = crate::js::from_json(&key)?;
        let value = crate::js::from_json(&value)?;
        let out = port::validate_config_entry(key, value)?;
        crate::js::to_json(&out)
    })
}

/// `isPerformanceModeExplicit`.
#[napi(js_name = "isPerformanceModeExplicit")]
pub fn is_performance_mode_explicit(raw_config: String) -> napi::Result<String> {
    run(move || {
        let raw_config = crate::js::from_json(&raw_config)?;
        let out = port::is_performance_mode_explicit(raw_config)?;
        crate::js::to_json(&out)
    })
}

/// `wasPerformanceModeAuto`.
#[napi(js_name = "wasPerformanceModeAuto")]
pub fn was_performance_mode_auto(config: String) -> napi::Result<String> {
    run(move || {
        let config = crate::js::from_json(&config)?;
        let out = port::was_performance_mode_auto(config)?;
        crate::js::to_json(&out)
    })
}

/// `reconcileConfigAliases`.
#[napi(js_name = "reconcileConfigAliases")]
pub fn reconcile_config_aliases(raw: String) -> napi::Result<String> {
    run(move || {
        let raw = crate::js::from_json(&raw)?;
        let out = port::reconcile_config_aliases(raw)?;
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

static S_NORMALIZE_MASCOT_CONFIG_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_MASCOT_CONFIG_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeMascotConfigValue` over the binary wire.
#[napi(js_name = "normalizeMascotConfigValueWire")]
pub fn normalize_mascot_config_value_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw: serde_json::Value = wire::read_value(r, &S_NORMALIZE_MASCOT_CONFIG_VALUE_0)?;
        let out = &port::normalize_mascot_config_value(raw)?;
        wire::write_value(w, out, &S_NORMALIZE_MASCOT_CONFIG_VALUE_OUT)?;
        Ok(())
    })
}

static S_VALIDATE_CONFIG_ENTRY_0: wire::Schema = wire::Schema::Dyn;
static S_VALIDATE_CONFIG_ENTRY_1: wire::Schema = wire::Schema::Dyn;
static S_VALIDATE_CONFIG_ENTRY_OUT: wire::Schema = wire::Schema::Dyn;

/// `validateConfigEntry` over the binary wire.
#[napi(js_name = "validateConfigEntryWire")]
pub fn validate_config_entry_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let key: serde_json::Value = wire::read_value(r, &S_VALIDATE_CONFIG_ENTRY_0)?;
        let value: serde_json::Value = wire::read_value(r, &S_VALIDATE_CONFIG_ENTRY_1)?;
        let out = &port::validate_config_entry(key, value)?;
        wire::write_value(w, out, &S_VALIDATE_CONFIG_ENTRY_OUT)?;
        Ok(())
    })
}

static S_IS_PERFORMANCE_MODE_EXPLICIT_0: wire::Schema = wire::Schema::Dyn;
static S_IS_PERFORMANCE_MODE_EXPLICIT_OUT: wire::Schema = wire::Schema::Dyn;

/// `isPerformanceModeExplicit` over the binary wire.
#[napi(js_name = "isPerformanceModeExplicitWire")]
pub fn is_performance_mode_explicit_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_config: serde_json::Value = wire::read_value(r, &S_IS_PERFORMANCE_MODE_EXPLICIT_0)?;
        let out = &port::is_performance_mode_explicit(raw_config)?;
        wire::write_value(w, out, &S_IS_PERFORMANCE_MODE_EXPLICIT_OUT)?;
        Ok(())
    })
}

static S_WAS_PERFORMANCE_MODE_AUTO_0: wire::Schema = wire::Schema::Dyn;
static S_WAS_PERFORMANCE_MODE_AUTO_OUT: wire::Schema = wire::Schema::Dyn;

/// `wasPerformanceModeAuto` over the binary wire.
#[napi(js_name = "wasPerformanceModeAutoWire")]
pub fn was_performance_mode_auto_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let config: serde_json::Value = wire::read_value(r, &S_WAS_PERFORMANCE_MODE_AUTO_0)?;
        let out = &port::was_performance_mode_auto(config)?;
        wire::write_value(w, out, &S_WAS_PERFORMANCE_MODE_AUTO_OUT)?;
        Ok(())
    })
}

static S_RECONCILE_CONFIG_ALIASES_0: wire::Schema = wire::Schema::Dyn;
static S_RECONCILE_CONFIG_ALIASES_OUT: wire::Schema = wire::Schema::Dyn;

/// `reconcileConfigAliases` over the binary wire.
#[napi(js_name = "reconcileConfigAliasesWire")]
pub fn reconcile_config_aliases_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw: serde_json::Value = wire::read_value(r, &S_RECONCILE_CONFIG_ALIASES_0)?;
        let out = &port::reconcile_config_aliases(raw)?;
        wire::write_value(w, out, &S_RECONCILE_CONFIG_ALIASES_OUT)?;
        Ok(())
    })
}
