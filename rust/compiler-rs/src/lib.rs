//! JS bindings for `src/compiler/`: generated from the signatures in `port.rs` by rust-anything.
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

/// `resolveBundleCachePathOption`.
#[napi(js_name = "resolveBundleCachePathOption")]
pub fn resolve_bundle_cache_path_option(opts: String) -> napi::Result<String> {
    run(move || {
        let opts = crate::js::from_json(&opts)?;
        let out = port::resolve_bundle_cache_path_option(opts)?;
        crate::js::to_json(&out)
    })
}

/// `isShardedCachePath`.
#[napi(js_name = "isShardedCachePath")]
pub fn is_sharded_cache_path(cache_path: String, opts: String) -> napi::Result<String> {
    run(move || {
        let cache_path = crate::js::from_json(&cache_path)?;
        let opts = crate::js::from_json(&opts)?;
        let out = port::is_sharded_cache_path(cache_path, opts)?;
        crate::js::to_json(&out)
    })
}

/// `resolveChannelCacheFormat`.
#[napi(js_name = "resolveChannelCacheFormat")]
pub fn resolve_channel_cache_format(channel_name: String) -> napi::Result<String> {
    run(move || {
        let channel_name = crate::js::from_json(&channel_name)?;
        let out = port::resolve_channel_cache_format(channel_name)?;
        crate::js::to_json(&out)
    })
}

/// `resolveChannelShardFilename`.
#[napi(js_name = "resolveChannelShardFilename")]
pub fn resolve_channel_shard_filename(channel_name: String) -> napi::Result<String> {
    run(move || {
        let channel_name = crate::js::from_json(&channel_name)?;
        let out = port::resolve_channel_shard_filename(channel_name)?;
        crate::js::to_json(&out)
    })
}

/// `resolveChannelStatsKey`.
#[napi(js_name = "resolveChannelStatsKey")]
pub fn resolve_channel_stats_key(channel_name: String) -> napi::Result<String> {
    run(move || {
        let channel_name = crate::js::from_json(&channel_name)?;
        let out = port::resolve_channel_stats_key(channel_name)?;
        crate::js::to_json(&out)
    })
}

/// `computeSourceStatsBinding`.
#[napi(js_name = "computeSourceStatsBinding")]
pub fn compute_source_stats_binding(
    plugin_version: String,
    scope_key: String,
    source_hash: String,
    source_stats: String,
) -> napi::Result<String> {
    run(move || {
        let plugin_version = crate::js::from_json(&plugin_version)?;
        let scope_key = crate::js::from_json(&scope_key)?;
        let source_hash = crate::js::from_json(&source_hash)?;
        let source_stats = crate::js::from_json(&source_stats)?;
        let out = port::compute_source_stats_binding(
            plugin_version,
            scope_key,
            source_hash,
            source_stats,
        )?;
        crate::js::to_json(&out)
    })
}

/// `isValidSourceStatsArray`.
#[napi(js_name = "isValidSourceStatsArray")]
pub fn is_valid_source_stats_array(stats: String) -> napi::Result<String> {
    run(move || {
        let stats = crate::js::from_json(&stats)?;
        let out = port::is_valid_source_stats_array(stats)?;
        crate::js::to_json(&out)
    })
}

/// `isValidBundleBaseTemplate`.
#[napi(js_name = "isValidBundleBaseTemplate")]
pub fn is_valid_bundle_base_template(parsed: String, arg1: String) -> napi::Result<String> {
    run(move || {
        let parsed = crate::js::from_json(&parsed)?;
        let arg1 = crate::js::from_json(&arg1)?;
        let out = port::is_valid_bundle_base_template(parsed, arg1)?;
        crate::js::to_json(&out)
    })
}

/// `isValidBundleCacheEntry`.
#[napi(js_name = "isValidBundleCacheEntry")]
pub fn is_valid_bundle_cache_entry(entry: String, base_template: String) -> napi::Result<String> {
    run(move || {
        let entry = crate::js::from_json(&entry)?;
        let base_template = crate::js::from_json(&base_template)?;
        let out = port::is_valid_bundle_cache_entry(entry, base_template)?;
        crate::js::to_json(&out)
    })
}

/// `isValidChannelCacheEntry`.
#[napi(js_name = "isValidChannelCacheEntry")]
pub fn is_valid_channel_cache_entry(channel_name: String, entry: String) -> napi::Result<String> {
    run(move || {
        let channel_name = crate::js::from_json(&channel_name)?;
        let entry = crate::js::from_json(&entry)?;
        let out = port::is_valid_channel_cache_entry(channel_name, entry)?;
        crate::js::to_json(&out)
    })
}

/// `extractValidChannelsMap`.
#[napi(js_name = "extractValidChannelsMap")]
pub fn extract_valid_channels_map(raw_channels: String) -> napi::Result<String> {
    run(move || {
        let raw_channels = crate::js::from_json(&raw_channels)?;
        let out = port::extract_valid_channels_map(raw_channels)?;
        crate::js::to_json(&out)
    })
}

/// `normalizeLangIdNode`.
#[napi(js_name = "normalizeLangIdNode")]
pub fn normalize_lang_id_node(raw_lang: String, fallback: String) -> napi::Result<String> {
    run(move || {
        let raw_lang = crate::js::from_json(&raw_lang)?;
        let fallback = crate::js::from_json(&fallback)?;
        let out = port::normalize_lang_id_node(raw_lang, fallback)?;
        crate::js::to_json(&out)
    })
}

/// `isIdChar`.
#[napi(js_name = "isIdChar")]
pub fn is_id_char(ch: String) -> napi::Result<String> {
    run(move || {
        let ch = crate::js::from_json(&ch)?;
        let out = port::is_id_char(ch)?;
        crate::js::to_json(&out)
    })
}

/// `needsSpace`.
#[napi(js_name = "needsSpace")]
pub fn needs_space(a: String, b: String) -> napi::Result<String> {
    run(move || {
        let a = crate::js::from_json(&a)?;
        let b = crate::js::from_json(&b)?;
        let out = port::needs_space(a, b)?;
        crate::js::to_json(&out)
    })
}

/// `hasLoneUtf16Surrogate`.
#[napi(js_name = "hasLoneUtf16Surrogate")]
pub fn has_lone_utf16_surrogate(str_val: String) -> napi::Result<String> {
    run(move || {
        let str_val = crate::js::from_json(&str_val)?;
        let out = port::has_lone_utf16_surrogate(str_val)?;
        crate::js::to_json(&out)
    })
}

/// `minifyGlsl`.
#[napi(js_name = "minifyGlsl")]
pub fn minify_glsl(glsl: String) -> napi::Result<String> {
    run(move || {
        let glsl = crate::js::from_json(&glsl)?;
        let out = port::minify_glsl(glsl)?;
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

static S_RESOLVE_BUNDLE_CACHE_PATH_OPTION_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_BUNDLE_CACHE_PATH_OPTION_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveBundleCachePathOption` over the binary wire.
#[napi(js_name = "resolveBundleCachePathOptionWire")]
pub fn resolve_bundle_cache_path_option_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let opts: Value = wire::read_value(r, &S_RESOLVE_BUNDLE_CACHE_PATH_OPTION_0)?;
        let out = &port::resolve_bundle_cache_path_option(opts)?;
        wire::write_value(w, out, &S_RESOLVE_BUNDLE_CACHE_PATH_OPTION_OUT)?;
        Ok(())
    })
}

static S_IS_SHARDED_CACHE_PATH_0: wire::Schema = wire::Schema::Dyn;
static S_IS_SHARDED_CACHE_PATH_1: wire::Schema = wire::Schema::Dyn;
static S_IS_SHARDED_CACHE_PATH_OUT: wire::Schema = wire::Schema::Dyn;

/// `isShardedCachePath` over the binary wire.
#[napi(js_name = "isShardedCachePathWire")]
pub fn is_sharded_cache_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let cache_path: Value = wire::read_value(r, &S_IS_SHARDED_CACHE_PATH_0)?;
        let opts: Value = wire::read_value(r, &S_IS_SHARDED_CACHE_PATH_1)?;
        let out = &port::is_sharded_cache_path(cache_path, opts)?;
        wire::write_value(w, out, &S_IS_SHARDED_CACHE_PATH_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_CHANNEL_CACHE_FORMAT_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_CHANNEL_CACHE_FORMAT_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveChannelCacheFormat` over the binary wire.
#[napi(js_name = "resolveChannelCacheFormatWire")]
pub fn resolve_channel_cache_format_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let channel_name: Value = wire::read_value(r, &S_RESOLVE_CHANNEL_CACHE_FORMAT_0)?;
        let out = &port::resolve_channel_cache_format(channel_name)?;
        wire::write_value(w, out, &S_RESOLVE_CHANNEL_CACHE_FORMAT_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_CHANNEL_SHARD_FILENAME_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_CHANNEL_SHARD_FILENAME_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveChannelShardFilename` over the binary wire.
#[napi(js_name = "resolveChannelShardFilenameWire")]
pub fn resolve_channel_shard_filename_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let channel_name: Value = wire::read_value(r, &S_RESOLVE_CHANNEL_SHARD_FILENAME_0)?;
        let out = &port::resolve_channel_shard_filename(channel_name)?;
        wire::write_value(w, out, &S_RESOLVE_CHANNEL_SHARD_FILENAME_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_CHANNEL_STATS_KEY_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_CHANNEL_STATS_KEY_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveChannelStatsKey` over the binary wire.
#[napi(js_name = "resolveChannelStatsKeyWire")]
pub fn resolve_channel_stats_key_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let channel_name: Value = wire::read_value(r, &S_RESOLVE_CHANNEL_STATS_KEY_0)?;
        let out = &port::resolve_channel_stats_key(channel_name)?;
        wire::write_value(w, out, &S_RESOLVE_CHANNEL_STATS_KEY_OUT)?;
        Ok(())
    })
}

static S_COMPUTE_SOURCE_STATS_BINDING_0: wire::Schema = wire::Schema::Dyn;
static S_COMPUTE_SOURCE_STATS_BINDING_1: wire::Schema = wire::Schema::Dyn;
static S_COMPUTE_SOURCE_STATS_BINDING_2: wire::Schema = wire::Schema::Dyn;
static S_COMPUTE_SOURCE_STATS_BINDING_3: wire::Schema = wire::Schema::Dyn;
static S_COMPUTE_SOURCE_STATS_BINDING_OUT: wire::Schema = wire::Schema::Dyn;

/// `computeSourceStatsBinding` over the binary wire.
#[napi(js_name = "computeSourceStatsBindingWire")]
pub fn compute_source_stats_binding_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let plugin_version: Value = wire::read_value(r, &S_COMPUTE_SOURCE_STATS_BINDING_0)?;
        let scope_key: Value = wire::read_value(r, &S_COMPUTE_SOURCE_STATS_BINDING_1)?;
        let source_hash: Value = wire::read_value(r, &S_COMPUTE_SOURCE_STATS_BINDING_2)?;
        let source_stats: Value = wire::read_value(r, &S_COMPUTE_SOURCE_STATS_BINDING_3)?;
        let out = &port::compute_source_stats_binding(
            plugin_version,
            scope_key,
            source_hash,
            source_stats,
        )?;
        wire::write_value(w, out, &S_COMPUTE_SOURCE_STATS_BINDING_OUT)?;
        Ok(())
    })
}

static S_IS_VALID_SOURCE_STATS_ARRAY_0: wire::Schema = wire::Schema::Dyn;
static S_IS_VALID_SOURCE_STATS_ARRAY_OUT: wire::Schema = wire::Schema::Dyn;

/// `isValidSourceStatsArray` over the binary wire.
#[napi(js_name = "isValidSourceStatsArrayWire")]
pub fn is_valid_source_stats_array_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let stats: Value = wire::read_value(r, &S_IS_VALID_SOURCE_STATS_ARRAY_0)?;
        let out = &port::is_valid_source_stats_array(stats)?;
        wire::write_value(w, out, &S_IS_VALID_SOURCE_STATS_ARRAY_OUT)?;
        Ok(())
    })
}

static S_IS_VALID_BUNDLE_BASE_TEMPLATE_0: wire::Schema = wire::Schema::Dyn;
static S_IS_VALID_BUNDLE_BASE_TEMPLATE_1: wire::Schema = wire::Schema::Dyn;
static S_IS_VALID_BUNDLE_BASE_TEMPLATE_OUT: wire::Schema = wire::Schema::Dyn;

/// `isValidBundleBaseTemplate` over the binary wire.
#[napi(js_name = "isValidBundleBaseTemplateWire")]
pub fn is_valid_bundle_base_template_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let parsed: Value = wire::read_value(r, &S_IS_VALID_BUNDLE_BASE_TEMPLATE_0)?;
        let arg1: Value = wire::read_value(r, &S_IS_VALID_BUNDLE_BASE_TEMPLATE_1)?;
        let out = &port::is_valid_bundle_base_template(parsed, arg1)?;
        wire::write_value(w, out, &S_IS_VALID_BUNDLE_BASE_TEMPLATE_OUT)?;
        Ok(())
    })
}

static S_IS_VALID_BUNDLE_CACHE_ENTRY_0: wire::Schema = wire::Schema::Dyn;
static S_IS_VALID_BUNDLE_CACHE_ENTRY_1: wire::Schema = wire::Schema::Dyn;
static S_IS_VALID_BUNDLE_CACHE_ENTRY_OUT: wire::Schema = wire::Schema::Dyn;

/// `isValidBundleCacheEntry` over the binary wire.
#[napi(js_name = "isValidBundleCacheEntryWire")]
pub fn is_valid_bundle_cache_entry_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let entry: Value = wire::read_value(r, &S_IS_VALID_BUNDLE_CACHE_ENTRY_0)?;
        let base_template: Value = wire::read_value(r, &S_IS_VALID_BUNDLE_CACHE_ENTRY_1)?;
        let out = &port::is_valid_bundle_cache_entry(entry, base_template)?;
        wire::write_value(w, out, &S_IS_VALID_BUNDLE_CACHE_ENTRY_OUT)?;
        Ok(())
    })
}

static S_IS_VALID_CHANNEL_CACHE_ENTRY_0: wire::Schema = wire::Schema::Dyn;
static S_IS_VALID_CHANNEL_CACHE_ENTRY_1: wire::Schema = wire::Schema::Dyn;
static S_IS_VALID_CHANNEL_CACHE_ENTRY_OUT: wire::Schema = wire::Schema::Dyn;

/// `isValidChannelCacheEntry` over the binary wire.
#[napi(js_name = "isValidChannelCacheEntryWire")]
pub fn is_valid_channel_cache_entry_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let channel_name: Value = wire::read_value(r, &S_IS_VALID_CHANNEL_CACHE_ENTRY_0)?;
        let entry: Value = wire::read_value(r, &S_IS_VALID_CHANNEL_CACHE_ENTRY_1)?;
        let out = &port::is_valid_channel_cache_entry(channel_name, entry)?;
        wire::write_value(w, out, &S_IS_VALID_CHANNEL_CACHE_ENTRY_OUT)?;
        Ok(())
    })
}

static S_EXTRACT_VALID_CHANNELS_MAP_0: wire::Schema = wire::Schema::Dyn;
static S_EXTRACT_VALID_CHANNELS_MAP_OUT: wire::Schema = wire::Schema::Dyn;

/// `extractValidChannelsMap` over the binary wire.
#[napi(js_name = "extractValidChannelsMapWire")]
pub fn extract_valid_channels_map_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_channels: Value = wire::read_value(r, &S_EXTRACT_VALID_CHANNELS_MAP_0)?;
        let out = &port::extract_valid_channels_map(raw_channels)?;
        wire::write_value(w, out, &S_EXTRACT_VALID_CHANNELS_MAP_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_LANG_ID_NODE_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_LANG_ID_NODE_1: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_LANG_ID_NODE_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeLangIdNode` over the binary wire.
#[napi(js_name = "normalizeLangIdNodeWire")]
pub fn normalize_lang_id_node_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_lang: Value = wire::read_value(r, &S_NORMALIZE_LANG_ID_NODE_0)?;
        let fallback: Value = wire::read_value(r, &S_NORMALIZE_LANG_ID_NODE_1)?;
        let out = &port::normalize_lang_id_node(raw_lang, fallback)?;
        wire::write_value(w, out, &S_NORMALIZE_LANG_ID_NODE_OUT)?;
        Ok(())
    })
}

static S_IS_ID_CHAR_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ID_CHAR_OUT: wire::Schema = wire::Schema::Dyn;

/// `isIdChar` over the binary wire.
#[napi(js_name = "isIdCharWire")]
pub fn is_id_char_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let ch: Value = wire::read_value(r, &S_IS_ID_CHAR_0)?;
        let out = &port::is_id_char(ch)?;
        wire::write_value(w, out, &S_IS_ID_CHAR_OUT)?;
        Ok(())
    })
}

static S_NEEDS_SPACE_0: wire::Schema = wire::Schema::Dyn;
static S_NEEDS_SPACE_1: wire::Schema = wire::Schema::Dyn;
static S_NEEDS_SPACE_OUT: wire::Schema = wire::Schema::Dyn;

/// `needsSpace` over the binary wire.
#[napi(js_name = "needsSpaceWire")]
pub fn needs_space_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let a: Value = wire::read_value(r, &S_NEEDS_SPACE_0)?;
        let b: Value = wire::read_value(r, &S_NEEDS_SPACE_1)?;
        let out = &port::needs_space(a, b)?;
        wire::write_value(w, out, &S_NEEDS_SPACE_OUT)?;
        Ok(())
    })
}

static S_HAS_LONE_UTF16_SURROGATE_0: wire::Schema = wire::Schema::Dyn;
static S_HAS_LONE_UTF16_SURROGATE_OUT: wire::Schema = wire::Schema::Dyn;

/// `hasLoneUtf16Surrogate` over the binary wire.
#[napi(js_name = "hasLoneUtf16SurrogateWire")]
pub fn has_lone_utf16_surrogate_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let str_val: Value = wire::read_value(r, &S_HAS_LONE_UTF16_SURROGATE_0)?;
        let out = &port::has_lone_utf16_surrogate(str_val)?;
        wire::write_value(w, out, &S_HAS_LONE_UTF16_SURROGATE_OUT)?;
        Ok(())
    })
}

static S_MINIFY_GLSL_0: wire::Schema = wire::Schema::Dyn;
static S_MINIFY_GLSL_OUT: wire::Schema = wire::Schema::Dyn;

/// `minifyGlsl` over the binary wire.
#[napi(js_name = "minifyGlslWire")]
pub fn minify_glsl_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let glsl: Value = wire::read_value(r, &S_MINIFY_GLSL_0)?;
        let out = &port::minify_glsl(glsl)?;
        wire::write_value(w, out, &S_MINIFY_GLSL_OUT)?;
        Ok(())
    })
}
