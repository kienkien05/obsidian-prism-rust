//! JS bindings for `src/utils/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `sha256Text`.
#[napi(js_name = "sha256Text")]
pub fn sha256_text(str_val: String) -> napi::Result<String> {
    run(move || {
        let str_val = crate::js::from_json(&str_val)?;
        let out = port::sha256_text(str_val)?;
        crate::js::to_json(&out)
    })
}

/// `computeHash`.
#[napi(js_name = "computeHash")]
pub fn compute_hash(str_val: String) -> napi::Result<String> {
    run(move || {
        let str_val = crate::js::from_json(&str_val)?;
        let out = port::compute_hash(str_val)?;
        crate::js::to_json(&out)
    })
}

/// `serializeJsonForEval`.
#[napi(js_name = "serializeJsonForEval")]
pub fn serialize_json_for_eval(val: String) -> napi::Result<String> {
    run(move || {
        let val = crate::js::from_json(&val)?;
        let out = port::serialize_json_for_eval(val)?;
        crate::js::to_json(&out)
    })
}

/// `normalizeServiceLocale`.
#[napi(js_name = "normalizeServiceLocale")]
pub fn normalize_service_locale(raw: String, fallback: String) -> napi::Result<String> {
    run(move || {
        let raw = crate::js::from_json(&raw)?;
        let fallback = crate::js::from_json(&fallback)?;
        let out = port::normalize_service_locale(raw, fallback)?;
        crate::js::to_json(&out)
    })
}

/// `detectSystemServiceLocale`.
#[napi(js_name = "detectSystemServiceLocale")]
pub fn detect_system_service_locale(opts: String) -> napi::Result<String> {
    run(move || {
        let opts = crate::js::from_json(&opts)?;
        let out = port::detect_system_service_locale(opts)?;
        crate::js::to_json(&out)
    })
}

/// `formatTemplate`.
#[napi(js_name = "formatTemplate")]
pub fn format_template(template: String, params: String) -> napi::Result<String> {
    run(move || {
        let template = crate::js::from_json(&template)?;
        let params = crate::js::from_json(&params)?;
        let out = port::format_template(template, params)?;
        crate::js::to_json(&out)
    })
}

/// `formatInstallSelfCheckSummaryLocalized`.
#[napi(js_name = "formatInstallSelfCheckSummaryLocalized")]
pub fn format_install_self_check_summary_localized(
    res: String,
    opts: String,
) -> napi::Result<String> {
    run(move || {
        let res = crate::js::from_json(&res)?;
        let opts = crate::js::from_json(&opts)?;
        let out = port::format_install_self_check_summary_localized(res, opts)?;
        crate::js::to_json(&out)
    })
}

/// `sanitizeBatchEchoText`.
#[napi(js_name = "sanitizeBatchEchoText")]
pub fn sanitize_batch_echo_text(text: String) -> napi::Result<String> {
    run(move || {
        let text = crate::js::from_json(&text)?;
        let out = port::sanitize_batch_echo_text(text)?;
        crate::js::to_json(&out)
    })
}

/// `isPathInsideRoot`.
#[napi(js_name = "isPathInsideRoot")]
pub fn is_path_inside_root(
    root_dir: String,
    candidate_path: String,
    allow_equal: String,
) -> napi::Result<String> {
    run(move || {
        let root_dir = crate::js::from_json(&root_dir)?;
        let candidate_path = crate::js::from_json(&candidate_path)?;
        let allow_equal = crate::js::from_json(&allow_equal)?;
        let out = port::is_path_inside_root(root_dir, candidate_path, allow_equal)?;
        crate::js::to_json(&out)
    })
}

/// `isSafeManagedRelPath`.
#[napi(js_name = "isSafeManagedRelPath")]
pub fn is_safe_managed_rel_path(rel_path: String, arg1: String) -> napi::Result<String> {
    run(move || {
        let rel_path = crate::js::from_json(&rel_path)?;
        let arg1 = crate::js::from_json(&arg1)?;
        let out = port::is_safe_managed_rel_path(rel_path, arg1)?;
        crate::js::to_json(&out)
    })
}

/// `shouldExcludeSyncRelPath`.
#[napi(js_name = "shouldExcludeSyncRelPath")]
pub fn should_exclude_sync_rel_path(rel_path: String) -> napi::Result<String> {
    run(move || {
        let rel_path = crate::js::from_json(&rel_path)?;
        let out = port::should_exclude_sync_rel_path(rel_path)?;
        crate::js::to_json(&out)
    })
}

/// `hasHiddenPathSegment`.
#[napi(js_name = "hasHiddenPathSegment")]
pub fn has_hidden_path_segment(rel_path: String) -> napi::Result<String> {
    run(move || {
        let rel_path = crate::js::from_json(&rel_path)?;
        let out = port::has_hidden_path_segment(rel_path)?;
        crate::js::to_json(&out)
    })
}

/// `normalizeSyncSubdirs`.
#[napi(js_name = "normalizeSyncSubdirs")]
pub fn normalize_sync_subdirs(raw_subdirs: String, opts: String) -> napi::Result<String> {
    run(move || {
        let raw_subdirs = crate::js::from_json(&raw_subdirs)?;
        let opts = crate::js::from_json(&opts)?;
        let out = port::normalize_sync_subdirs(raw_subdirs, opts)?;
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

static S_SHA256_TEXT_0: wire::Schema = wire::Schema::Dyn;
static S_SHA256_TEXT_OUT: wire::Schema = wire::Schema::Dyn;

/// `sha256Text` over the binary wire.
#[napi(js_name = "sha256TextWire")]
pub fn sha256_text_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str_val: Value = wire::read_value(r, &S_SHA256_TEXT_0)?;
        let out = &port::sha256_text(str_val)?;
        wire::write_value(w, out, &S_SHA256_TEXT_OUT)?;
        Ok(())
    })
}

static S_COMPUTE_HASH_0: wire::Schema = wire::Schema::Dyn;
static S_COMPUTE_HASH_OUT: wire::Schema = wire::Schema::Dyn;

/// `computeHash` over the binary wire.
#[napi(js_name = "computeHashWire")]
pub fn compute_hash_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str_val: Value = wire::read_value(r, &S_COMPUTE_HASH_0)?;
        let out = &port::compute_hash(str_val)?;
        wire::write_value(w, out, &S_COMPUTE_HASH_OUT)?;
        Ok(())
    })
}

static S_SERIALIZE_JSON_FOR_EVAL_0: wire::Schema = wire::Schema::Dyn;
static S_SERIALIZE_JSON_FOR_EVAL_OUT: wire::Schema = wire::Schema::Dyn;

/// `serializeJsonForEval` over the binary wire.
#[napi(js_name = "serializeJsonForEvalWire")]
pub fn serialize_json_for_eval_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let val: Value = wire::read_value(r, &S_SERIALIZE_JSON_FOR_EVAL_0)?;
        let out = &port::serialize_json_for_eval(val)?;
        wire::write_value(w, out, &S_SERIALIZE_JSON_FOR_EVAL_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_SERVICE_LOCALE_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_SERVICE_LOCALE_1: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_SERVICE_LOCALE_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeServiceLocale` over the binary wire.
#[napi(js_name = "normalizeServiceLocaleWire")]
pub fn normalize_service_locale_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw: Value = wire::read_value(r, &S_NORMALIZE_SERVICE_LOCALE_0)?;
        let fallback: Value = wire::read_value(r, &S_NORMALIZE_SERVICE_LOCALE_1)?;
        let out = &port::normalize_service_locale(raw, fallback)?;
        wire::write_value(w, out, &S_NORMALIZE_SERVICE_LOCALE_OUT)?;
        Ok(())
    })
}

static S_DETECT_SYSTEM_SERVICE_LOCALE_0: wire::Schema = wire::Schema::Dyn;
static S_DETECT_SYSTEM_SERVICE_LOCALE_OUT: wire::Schema = wire::Schema::Dyn;

/// `detectSystemServiceLocale` over the binary wire.
#[napi(js_name = "detectSystemServiceLocaleWire")]
pub fn detect_system_service_locale_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let opts: Value = wire::read_value(r, &S_DETECT_SYSTEM_SERVICE_LOCALE_0)?;
        let out = &port::detect_system_service_locale(opts)?;
        wire::write_value(w, out, &S_DETECT_SYSTEM_SERVICE_LOCALE_OUT)?;
        Ok(())
    })
}

static S_FORMAT_TEMPLATE_0: wire::Schema = wire::Schema::Dyn;
static S_FORMAT_TEMPLATE_1: wire::Schema = wire::Schema::Dyn;
static S_FORMAT_TEMPLATE_OUT: wire::Schema = wire::Schema::Dyn;

/// `formatTemplate` over the binary wire.
#[napi(js_name = "formatTemplateWire")]
pub fn format_template_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let template: Value = wire::read_value(r, &S_FORMAT_TEMPLATE_0)?;
        let params: Value = wire::read_value(r, &S_FORMAT_TEMPLATE_1)?;
        let out = &port::format_template(template, params)?;
        wire::write_value(w, out, &S_FORMAT_TEMPLATE_OUT)?;
        Ok(())
    })
}

static S_FORMAT_INSTALL_SELF_CHECK_SUMMARY_LOCALIZED_0: wire::Schema = wire::Schema::Dyn;
static S_FORMAT_INSTALL_SELF_CHECK_SUMMARY_LOCALIZED_1: wire::Schema = wire::Schema::Dyn;
static S_FORMAT_INSTALL_SELF_CHECK_SUMMARY_LOCALIZED_OUT: wire::Schema = wire::Schema::Dyn;

/// `formatInstallSelfCheckSummaryLocalized` over the binary wire.
#[napi(js_name = "formatInstallSelfCheckSummaryLocalizedWire")]
pub fn format_install_self_check_summary_localized_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let res: Value = wire::read_value(r, &S_FORMAT_INSTALL_SELF_CHECK_SUMMARY_LOCALIZED_0)?;
        let opts: Value = wire::read_value(r, &S_FORMAT_INSTALL_SELF_CHECK_SUMMARY_LOCALIZED_1)?;
        let out = &port::format_install_self_check_summary_localized(res, opts)?;
        wire::write_value(w, out, &S_FORMAT_INSTALL_SELF_CHECK_SUMMARY_LOCALIZED_OUT)?;
        Ok(())
    })
}

static S_SANITIZE_BATCH_ECHO_TEXT_0: wire::Schema = wire::Schema::Dyn;
static S_SANITIZE_BATCH_ECHO_TEXT_OUT: wire::Schema = wire::Schema::Dyn;

/// `sanitizeBatchEchoText` over the binary wire.
#[napi(js_name = "sanitizeBatchEchoTextWire")]
pub fn sanitize_batch_echo_text_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: Value = wire::read_value(r, &S_SANITIZE_BATCH_ECHO_TEXT_0)?;
        let out = &port::sanitize_batch_echo_text(text)?;
        wire::write_value(w, out, &S_SANITIZE_BATCH_ECHO_TEXT_OUT)?;
        Ok(())
    })
}

static S_IS_PATH_INSIDE_ROOT_0: wire::Schema = wire::Schema::Dyn;
static S_IS_PATH_INSIDE_ROOT_1: wire::Schema = wire::Schema::Dyn;
static S_IS_PATH_INSIDE_ROOT_2: wire::Schema = wire::Schema::Dyn;
static S_IS_PATH_INSIDE_ROOT_OUT: wire::Schema = wire::Schema::Dyn;

/// `isPathInsideRoot` over the binary wire.
#[napi(js_name = "isPathInsideRootWire")]
pub fn is_path_inside_root_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let root_dir: Value = wire::read_value(r, &S_IS_PATH_INSIDE_ROOT_0)?;
        let candidate_path: Value = wire::read_value(r, &S_IS_PATH_INSIDE_ROOT_1)?;
        let allow_equal: Value = wire::read_value(r, &S_IS_PATH_INSIDE_ROOT_2)?;
        let out = &port::is_path_inside_root(root_dir, candidate_path, allow_equal)?;
        wire::write_value(w, out, &S_IS_PATH_INSIDE_ROOT_OUT)?;
        Ok(())
    })
}

static S_IS_SAFE_MANAGED_REL_PATH_0: wire::Schema = wire::Schema::Dyn;
static S_IS_SAFE_MANAGED_REL_PATH_1: wire::Schema = wire::Schema::Dyn;
static S_IS_SAFE_MANAGED_REL_PATH_OUT: wire::Schema = wire::Schema::Dyn;

/// `isSafeManagedRelPath` over the binary wire.
#[napi(js_name = "isSafeManagedRelPathWire")]
pub fn is_safe_managed_rel_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let rel_path: Value = wire::read_value(r, &S_IS_SAFE_MANAGED_REL_PATH_0)?;
        let arg1: Value = wire::read_value(r, &S_IS_SAFE_MANAGED_REL_PATH_1)?;
        let out = &port::is_safe_managed_rel_path(rel_path, arg1)?;
        wire::write_value(w, out, &S_IS_SAFE_MANAGED_REL_PATH_OUT)?;
        Ok(())
    })
}

static S_SHOULD_EXCLUDE_SYNC_REL_PATH_0: wire::Schema = wire::Schema::Dyn;
static S_SHOULD_EXCLUDE_SYNC_REL_PATH_OUT: wire::Schema = wire::Schema::Dyn;

/// `shouldExcludeSyncRelPath` over the binary wire.
#[napi(js_name = "shouldExcludeSyncRelPathWire")]
pub fn should_exclude_sync_rel_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let rel_path: Value = wire::read_value(r, &S_SHOULD_EXCLUDE_SYNC_REL_PATH_0)?;
        let out = &port::should_exclude_sync_rel_path(rel_path)?;
        wire::write_value(w, out, &S_SHOULD_EXCLUDE_SYNC_REL_PATH_OUT)?;
        Ok(())
    })
}

static S_HAS_HIDDEN_PATH_SEGMENT_0: wire::Schema = wire::Schema::Dyn;
static S_HAS_HIDDEN_PATH_SEGMENT_OUT: wire::Schema = wire::Schema::Dyn;

/// `hasHiddenPathSegment` over the binary wire.
#[napi(js_name = "hasHiddenPathSegmentWire")]
pub fn has_hidden_path_segment_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let rel_path: Value = wire::read_value(r, &S_HAS_HIDDEN_PATH_SEGMENT_0)?;
        let out = &port::has_hidden_path_segment(rel_path)?;
        wire::write_value(w, out, &S_HAS_HIDDEN_PATH_SEGMENT_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_SYNC_SUBDIRS_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_SYNC_SUBDIRS_1: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_SYNC_SUBDIRS_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeSyncSubdirs` over the binary wire.
#[napi(js_name = "normalizeSyncSubdirsWire")]
pub fn normalize_sync_subdirs_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_subdirs: Value = wire::read_value(r, &S_NORMALIZE_SYNC_SUBDIRS_0)?;
        let opts: Value = wire::read_value(r, &S_NORMALIZE_SYNC_SUBDIRS_1)?;
        let out = &port::normalize_sync_subdirs(raw_subdirs, opts)?;
        wire::write_value(w, out, &S_NORMALIZE_SYNC_SUBDIRS_OUT)?;
        Ok(())
    })
}
