//! JS bindings for `src/platform/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `isElectronHostBinaryPath`.
#[napi(js_name = "isElectronHostBinaryPath")]
pub fn is_electron_host_binary_path(raw_path: String) -> napi::Result<String> {
    run(move || {
        let raw_path = crate::js::from_json(&raw_path)?;
        let out = port::is_electron_host_binary_path(raw_path)?;
        crate::js::to_json(&out)
    })
}

/// `normalizeLoopbackPort`.
#[napi(js_name = "normalizeLoopbackPort")]
pub fn normalize_loopback_port(raw_port: String) -> napi::Result<String> {
    run(move || {
        let raw_port = crate::js::from_json(&raw_port)?;
        let out = port::normalize_loopback_port(raw_port)?;
        crate::js::to_json(&out)
    })
}

/// `isAntigravityCdpVersionInfo`.
#[napi(js_name = "isAntigravityCdpVersionInfo")]
pub fn is_antigravity_cdp_version_info(info: String, port: String) -> napi::Result<String> {
    run(move || {
        let info = crate::js::from_json(&info)?;
        let port = crate::js::from_json(&port)?;
        let out = port::is_antigravity_cdp_version_info(info, port)?;
        crate::js::to_json(&out)
    })
}

/// `isProtectedUserPath`.
#[napi(js_name = "isProtectedUserPath")]
pub fn is_protected_user_path(rel_path: String, protected_paths: String) -> napi::Result<String> {
    run(move || {
        let rel_path = crate::js::from_json(&rel_path)?;
        let protected_paths = crate::js::from_json(&protected_paths)?;
        let out = port::is_protected_user_path(rel_path, protected_paths)?;
        crate::js::to_json(&out)
    })
}

/// `mergeProtectedUserPaths`.
#[napi(js_name = "mergeProtectedUserPaths")]
pub fn merge_protected_user_paths(extra_protected_paths: String) -> napi::Result<String> {
    run(move || {
        let extra_protected_paths = crate::js::from_json(&extra_protected_paths)?;
        let out = port::merge_protected_user_paths(extra_protected_paths)?;
        crate::js::to_json(&out)
    })
}

/// `classifyObsoleteCandidate`.
#[napi(js_name = "classifyObsoleteCandidate")]
pub fn classify_obsolete_candidate(
    rel_path: String,
    protected_paths: String,
) -> napi::Result<String> {
    run(move || {
        let rel_path = crate::js::from_json(&rel_path)?;
        let protected_paths = crate::js::from_json(&protected_paths)?;
        let out = port::classify_obsolete_candidate(rel_path, protected_paths)?;
        crate::js::to_json(&out)
    })
}

/// `matchesExpectedDaemonSignature`.
#[napi(js_name = "matchesExpectedDaemonSignature")]
pub fn matches_expected_daemon_signature(
    image_name: String,
    command_line: String,
    opts: String,
) -> napi::Result<String> {
    run(move || {
        let image_name = crate::js::from_json(&image_name)?;
        let command_line = crate::js::from_json(&command_line)?;
        let opts = crate::js::from_json(&opts)?;
        let out = port::matches_expected_daemon_signature(image_name, command_line, opts)?;
        crate::js::to_json(&out)
    })
}

/// `parseWindowsTasklistCsv`.
#[napi(js_name = "parseWindowsTasklistCsv")]
pub fn parse_windows_tasklist_csv(csv_text: String) -> napi::Result<String> {
    run(move || {
        let csv_text = crate::js::from_json(&csv_text)?;
        let out = port::parse_windows_tasklist_csv(csv_text)?;
        crate::js::to_json(&out)
    })
}

/// `normalizeMacAppBundlePath`.
#[napi(js_name = "normalizeMacAppBundlePath")]
pub fn normalize_mac_app_bundle_path(raw_path: String) -> napi::Result<String> {
    run(move || {
        let raw_path = crate::js::from_json(&raw_path)?;
        let out = port::normalize_mac_app_bundle_path(raw_path)?;
        crate::js::to_json(&out)
    })
}

/// `hasRemoteDebuggingPortSwitch`.
#[napi(js_name = "hasRemoteDebuggingPortSwitch")]
pub fn has_remote_debugging_port_switch(command_line: String) -> napi::Result<String> {
    run(move || {
        let command_line = crate::js::from_json(&command_line)?;
        let out = port::has_remote_debugging_port_switch(command_line)?;
        crate::js::to_json(&out)
    })
}

/// `appendCdpFlagToArguments`.
#[napi(js_name = "appendCdpFlagToArguments")]
pub fn append_cdp_flag_to_arguments(raw_args: String) -> napi::Result<String> {
    run(move || {
        let raw_args = crate::js::from_json(&raw_args)?;
        let out = port::append_cdp_flag_to_arguments(raw_args)?;
        crate::js::to_json(&out)
    })
}

/// `stripCdpFlagFromArguments`.
#[napi(js_name = "stripCdpFlagFromArguments")]
pub fn strip_cdp_flag_from_arguments(raw_args: String) -> napi::Result<String> {
    run(move || {
        let raw_args = crate::js::from_json(&raw_args)?;
        let out = port::strip_cdp_flag_from_arguments(raw_args)?;
        crate::js::to_json(&out)
    })
}

/// `isAntigravityShortcutTarget`.
#[napi(js_name = "isAntigravityShortcutTarget")]
pub fn is_antigravity_shortcut_target(target_path: String) -> napi::Result<String> {
    run(move || {
        let target_path = crate::js::from_json(&target_path)?;
        let out = port::is_antigravity_shortcut_target(target_path)?;
        crate::js::to_json(&out)
    })
}

/// `isAntigravityLinuxTarget`.
#[napi(js_name = "isAntigravityLinuxTarget")]
pub fn is_antigravity_linux_target(target_path: String) -> napi::Result<String> {
    run(move || {
        let target_path = crate::js::from_json(&target_path)?;
        let out = port::is_antigravity_linux_target(target_path)?;
        crate::js::to_json(&out)
    })
}

/// `isMainAntigravityProcessSignature`.
#[napi(js_name = "isMainAntigravityProcessSignature")]
pub fn is_main_antigravity_process_signature(
    image_name: String,
    command_line: String,
) -> napi::Result<String> {
    run(move || {
        let image_name = crate::js::from_json(&image_name)?;
        let command_line = crate::js::from_json(&command_line)?;
        let out = port::is_main_antigravity_process_signature(image_name, command_line)?;
        crate::js::to_json(&out)
    })
}

/// `parseRegQueryValue`.
#[napi(js_name = "parseRegQueryValue")]
pub fn parse_reg_query_value(output: String, value_name: String) -> napi::Result<String> {
    run(move || {
        let output = crate::js::from_json(&output)?;
        let value_name = crate::js::from_json(&value_name)?;
        let out = port::parse_reg_query_value(output, value_name)?;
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

static S_IS_ELECTRON_HOST_BINARY_PATH_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ELECTRON_HOST_BINARY_PATH_OUT: wire::Schema = wire::Schema::Dyn;

/// `isElectronHostBinaryPath` over the binary wire.
#[napi(js_name = "isElectronHostBinaryPathWire")]
pub fn is_electron_host_binary_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_path: Value = wire::read_value(r, &S_IS_ELECTRON_HOST_BINARY_PATH_0)?;
        let out = &port::is_electron_host_binary_path(raw_path)?;
        wire::write_value(w, out, &S_IS_ELECTRON_HOST_BINARY_PATH_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_LOOPBACK_PORT_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_LOOPBACK_PORT_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeLoopbackPort` over the binary wire.
#[napi(js_name = "normalizeLoopbackPortWire")]
pub fn normalize_loopback_port_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_port: Value = wire::read_value(r, &S_NORMALIZE_LOOPBACK_PORT_0)?;
        let out = &port::normalize_loopback_port(raw_port)?;
        wire::write_value(w, out, &S_NORMALIZE_LOOPBACK_PORT_OUT)?;
        Ok(())
    })
}

static S_IS_ANTIGRAVITY_CDP_VERSION_INFO_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ANTIGRAVITY_CDP_VERSION_INFO_1: wire::Schema = wire::Schema::Dyn;
static S_IS_ANTIGRAVITY_CDP_VERSION_INFO_OUT: wire::Schema = wire::Schema::Dyn;

/// `isAntigravityCdpVersionInfo` over the binary wire.
#[napi(js_name = "isAntigravityCdpVersionInfoWire")]
pub fn is_antigravity_cdp_version_info_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let info: Value = wire::read_value(r, &S_IS_ANTIGRAVITY_CDP_VERSION_INFO_0)?;
        let port: Value = wire::read_value(r, &S_IS_ANTIGRAVITY_CDP_VERSION_INFO_1)?;
        let out = &port::is_antigravity_cdp_version_info(info, port)?;
        wire::write_value(w, out, &S_IS_ANTIGRAVITY_CDP_VERSION_INFO_OUT)?;
        Ok(())
    })
}

static S_IS_PROTECTED_USER_PATH_0: wire::Schema = wire::Schema::Dyn;
static S_IS_PROTECTED_USER_PATH_1: wire::Schema = wire::Schema::Dyn;
static S_IS_PROTECTED_USER_PATH_OUT: wire::Schema = wire::Schema::Dyn;

/// `isProtectedUserPath` over the binary wire.
#[napi(js_name = "isProtectedUserPathWire")]
pub fn is_protected_user_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let rel_path: Value = wire::read_value(r, &S_IS_PROTECTED_USER_PATH_0)?;
        let protected_paths: Value = wire::read_value(r, &S_IS_PROTECTED_USER_PATH_1)?;
        let out = &port::is_protected_user_path(rel_path, protected_paths)?;
        wire::write_value(w, out, &S_IS_PROTECTED_USER_PATH_OUT)?;
        Ok(())
    })
}

static S_MERGE_PROTECTED_USER_PATHS_0: wire::Schema = wire::Schema::Dyn;
static S_MERGE_PROTECTED_USER_PATHS_OUT: wire::Schema = wire::Schema::Dyn;

/// `mergeProtectedUserPaths` over the binary wire.
#[napi(js_name = "mergeProtectedUserPathsWire")]
pub fn merge_protected_user_paths_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let extra_protected_paths: Value = wire::read_value(r, &S_MERGE_PROTECTED_USER_PATHS_0)?;
        let out = &port::merge_protected_user_paths(extra_protected_paths)?;
        wire::write_value(w, out, &S_MERGE_PROTECTED_USER_PATHS_OUT)?;
        Ok(())
    })
}

static S_CLASSIFY_OBSOLETE_CANDIDATE_0: wire::Schema = wire::Schema::Dyn;
static S_CLASSIFY_OBSOLETE_CANDIDATE_1: wire::Schema = wire::Schema::Dyn;
static S_CLASSIFY_OBSOLETE_CANDIDATE_OUT: wire::Schema = wire::Schema::Dyn;

/// `classifyObsoleteCandidate` over the binary wire.
#[napi(js_name = "classifyObsoleteCandidateWire")]
pub fn classify_obsolete_candidate_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let rel_path: Value = wire::read_value(r, &S_CLASSIFY_OBSOLETE_CANDIDATE_0)?;
        let protected_paths: Value = wire::read_value(r, &S_CLASSIFY_OBSOLETE_CANDIDATE_1)?;
        let out = &port::classify_obsolete_candidate(rel_path, protected_paths)?;
        wire::write_value(w, out, &S_CLASSIFY_OBSOLETE_CANDIDATE_OUT)?;
        Ok(())
    })
}

static S_MATCHES_EXPECTED_DAEMON_SIGNATURE_0: wire::Schema = wire::Schema::Dyn;
static S_MATCHES_EXPECTED_DAEMON_SIGNATURE_1: wire::Schema = wire::Schema::Dyn;
static S_MATCHES_EXPECTED_DAEMON_SIGNATURE_2: wire::Schema = wire::Schema::Dyn;
static S_MATCHES_EXPECTED_DAEMON_SIGNATURE_OUT: wire::Schema = wire::Schema::Dyn;

/// `matchesExpectedDaemonSignature` over the binary wire.
#[napi(js_name = "matchesExpectedDaemonSignatureWire")]
pub fn matches_expected_daemon_signature_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let image_name: Value = wire::read_value(r, &S_MATCHES_EXPECTED_DAEMON_SIGNATURE_0)?;
        let command_line: Value = wire::read_value(r, &S_MATCHES_EXPECTED_DAEMON_SIGNATURE_1)?;
        let opts: Value = wire::read_value(r, &S_MATCHES_EXPECTED_DAEMON_SIGNATURE_2)?;
        let out = &port::matches_expected_daemon_signature(image_name, command_line, opts)?;
        wire::write_value(w, out, &S_MATCHES_EXPECTED_DAEMON_SIGNATURE_OUT)?;
        Ok(())
    })
}

static S_PARSE_WINDOWS_TASKLIST_CSV_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_WINDOWS_TASKLIST_CSV_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseWindowsTasklistCsv` over the binary wire.
#[napi(js_name = "parseWindowsTasklistCsvWire")]
pub fn parse_windows_tasklist_csv_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let csv_text: Value = wire::read_value(r, &S_PARSE_WINDOWS_TASKLIST_CSV_0)?;
        let out = &port::parse_windows_tasklist_csv(csv_text)?;
        wire::write_value(w, out, &S_PARSE_WINDOWS_TASKLIST_CSV_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_MAC_APP_BUNDLE_PATH_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_MAC_APP_BUNDLE_PATH_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeMacAppBundlePath` over the binary wire.
#[napi(js_name = "normalizeMacAppBundlePathWire")]
pub fn normalize_mac_app_bundle_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_path: Value = wire::read_value(r, &S_NORMALIZE_MAC_APP_BUNDLE_PATH_0)?;
        let out = &port::normalize_mac_app_bundle_path(raw_path)?;
        wire::write_value(w, out, &S_NORMALIZE_MAC_APP_BUNDLE_PATH_OUT)?;
        Ok(())
    })
}

static S_HAS_REMOTE_DEBUGGING_PORT_SWITCH_0: wire::Schema = wire::Schema::Dyn;
static S_HAS_REMOTE_DEBUGGING_PORT_SWITCH_OUT: wire::Schema = wire::Schema::Dyn;

/// `hasRemoteDebuggingPortSwitch` over the binary wire.
#[napi(js_name = "hasRemoteDebuggingPortSwitchWire")]
pub fn has_remote_debugging_port_switch_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let command_line: Value = wire::read_value(r, &S_HAS_REMOTE_DEBUGGING_PORT_SWITCH_0)?;
        let out = &port::has_remote_debugging_port_switch(command_line)?;
        wire::write_value(w, out, &S_HAS_REMOTE_DEBUGGING_PORT_SWITCH_OUT)?;
        Ok(())
    })
}

static S_APPEND_CDP_FLAG_TO_ARGUMENTS_0: wire::Schema = wire::Schema::Dyn;
static S_APPEND_CDP_FLAG_TO_ARGUMENTS_OUT: wire::Schema = wire::Schema::Dyn;

/// `appendCdpFlagToArguments` over the binary wire.
#[napi(js_name = "appendCdpFlagToArgumentsWire")]
pub fn append_cdp_flag_to_arguments_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_args: Value = wire::read_value(r, &S_APPEND_CDP_FLAG_TO_ARGUMENTS_0)?;
        let out = &port::append_cdp_flag_to_arguments(raw_args)?;
        wire::write_value(w, out, &S_APPEND_CDP_FLAG_TO_ARGUMENTS_OUT)?;
        Ok(())
    })
}

static S_STRIP_CDP_FLAG_FROM_ARGUMENTS_0: wire::Schema = wire::Schema::Dyn;
static S_STRIP_CDP_FLAG_FROM_ARGUMENTS_OUT: wire::Schema = wire::Schema::Dyn;

/// `stripCdpFlagFromArguments` over the binary wire.
#[napi(js_name = "stripCdpFlagFromArgumentsWire")]
pub fn strip_cdp_flag_from_arguments_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_args: Value = wire::read_value(r, &S_STRIP_CDP_FLAG_FROM_ARGUMENTS_0)?;
        let out = &port::strip_cdp_flag_from_arguments(raw_args)?;
        wire::write_value(w, out, &S_STRIP_CDP_FLAG_FROM_ARGUMENTS_OUT)?;
        Ok(())
    })
}

static S_IS_ANTIGRAVITY_SHORTCUT_TARGET_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ANTIGRAVITY_SHORTCUT_TARGET_OUT: wire::Schema = wire::Schema::Dyn;

/// `isAntigravityShortcutTarget` over the binary wire.
#[napi(js_name = "isAntigravityShortcutTargetWire")]
pub fn is_antigravity_shortcut_target_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let target_path: Value = wire::read_value(r, &S_IS_ANTIGRAVITY_SHORTCUT_TARGET_0)?;
        let out = &port::is_antigravity_shortcut_target(target_path)?;
        wire::write_value(w, out, &S_IS_ANTIGRAVITY_SHORTCUT_TARGET_OUT)?;
        Ok(())
    })
}

static S_IS_ANTIGRAVITY_LINUX_TARGET_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ANTIGRAVITY_LINUX_TARGET_OUT: wire::Schema = wire::Schema::Dyn;

/// `isAntigravityLinuxTarget` over the binary wire.
#[napi(js_name = "isAntigravityLinuxTargetWire")]
pub fn is_antigravity_linux_target_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let target_path: Value = wire::read_value(r, &S_IS_ANTIGRAVITY_LINUX_TARGET_0)?;
        let out = &port::is_antigravity_linux_target(target_path)?;
        wire::write_value(w, out, &S_IS_ANTIGRAVITY_LINUX_TARGET_OUT)?;
        Ok(())
    })
}

static S_IS_MAIN_ANTIGRAVITY_PROCESS_SIGNATURE_0: wire::Schema = wire::Schema::Dyn;
static S_IS_MAIN_ANTIGRAVITY_PROCESS_SIGNATURE_1: wire::Schema = wire::Schema::Dyn;
static S_IS_MAIN_ANTIGRAVITY_PROCESS_SIGNATURE_OUT: wire::Schema = wire::Schema::Dyn;

/// `isMainAntigravityProcessSignature` over the binary wire.
#[napi(js_name = "isMainAntigravityProcessSignatureWire")]
pub fn is_main_antigravity_process_signature_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let image_name: Value = wire::read_value(r, &S_IS_MAIN_ANTIGRAVITY_PROCESS_SIGNATURE_0)?;
        let command_line: Value = wire::read_value(r, &S_IS_MAIN_ANTIGRAVITY_PROCESS_SIGNATURE_1)?;
        let out = &port::is_main_antigravity_process_signature(image_name, command_line)?;
        wire::write_value(w, out, &S_IS_MAIN_ANTIGRAVITY_PROCESS_SIGNATURE_OUT)?;
        Ok(())
    })
}

static S_PARSE_REG_QUERY_VALUE_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_REG_QUERY_VALUE_1: wire::Schema = wire::Schema::Dyn;
static S_PARSE_REG_QUERY_VALUE_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseRegQueryValue` over the binary wire.
#[napi(js_name = "parseRegQueryValueWire")]
pub fn parse_reg_query_value_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let output: Value = wire::read_value(r, &S_PARSE_REG_QUERY_VALUE_0)?;
        let value_name: Value = wire::read_value(r, &S_PARSE_REG_QUERY_VALUE_1)?;
        let out = &port::parse_reg_query_value(output, value_name)?;
        wire::write_value(w, out, &S_PARSE_REG_QUERY_VALUE_OUT)?;
        Ok(())
    })
}
