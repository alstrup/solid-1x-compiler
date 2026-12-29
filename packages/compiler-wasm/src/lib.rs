//! Plain WebAssembly (no WASI, no threads) entry to the Solid 1.x Oxc compiler.
//! ABI: the host writes UTF-8 source and options into buffers from `alloc`,
//! calls `transform`, and reads `[status u8][utf8 payload]` at the returned
//! pointer (length via `result_len`). Status 0 is code, 1 is an error message,
//! 2 is the source map JSON, a NUL byte, then code (JSON holds no raw NUL). Options are `key=value` lines.
use dom_expressions_compiler::{compile, CompileOptions};
use std::cell::RefCell;

thread_local! { static RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len.max(1));
    let pointer = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    pointer
}

/// # Safety
/// `pointer`/`capacity` must come from `alloc`.
#[no_mangle]
pub unsafe extern "C" fn dealloc(pointer: *mut u8, capacity: usize) {
    drop(Vec::from_raw_parts(pointer, 0, capacity.max(1)));
}

fn parse_options(text: &str) -> CompileOptions {
    let mut options = CompileOptions::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        let flag = value == "true";
        match key {
            "filename" => options.filename = Some(value.to_string()),
            "moduleName" => options.module_name = value.to_string(),
            "hydratable" => options.hydratable = flag,
            "sourceMap" => options.source_map = flag,
            "contextToCustomElements" => options.context_to_custom_elements = flag,
            "wrapConditionals" => options.wrap_conditionals = flag,
            "delegateEvents" => options.delegate_events = flag,
            "builtIns" => {
                options.built_ins = value.split(',').filter(|name| !name.is_empty()).map(str::to_string).collect()
            }
            _ => {}
        }
    }
    options
}

/// # Safety
/// Both ranges must be valid UTF-8 written by the host into `alloc` buffers.
#[no_mangle]
pub unsafe extern "C" fn transform(source: *const u8, source_len: usize, options: *const u8, options_len: usize) -> *const u8 {
    let source = std::str::from_utf8_unchecked(std::slice::from_raw_parts(source, source_len));
    let options = std::str::from_utf8_unchecked(std::slice::from_raw_parts(options, options_len));
    let (status, payload) = match compile(source, &parse_options(options)) {
        Ok(output) => match output.source_map {
            Some(map) => (2u8, format!("{}\0{}", map, output.code)),
            None => (0u8, output.code),
        },
        Err(error) => (1u8, error.to_string()),
    };
    RESULT.with(|result| {
        let mut result = result.borrow_mut();
        result.clear();
        result.push(status);
        result.extend_from_slice(payload.as_bytes());
        result.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn result_len() -> usize {
    RESULT.with(|result| result.borrow().len())
}
