//! Runs the constructors of C++ statics once, when the page instantiates the module.
//!
//! wasm-ld links a module that never calls `__wasm_call_ctors` as a WASI command, which lives for
//! one call. It then wraps every exported function in a call to the constructors, so they run
//! again on each call from the page. The call below makes the module a library instead, which
//! runs them only here.

use wasm_bindgen::prelude::wasm_bindgen;

unsafe extern "C" {
    fn __wasm_call_ctors();
}

/// Runs the constructors before the page calls any export, because wasm-bindgen's glue calls
/// start functions right after instantiation. wasm-bindgen-test does not call start functions, so
/// a wasm test that reaches C++ statics finds them unconstructed.
#[wasm_bindgen(start)]
fn run_constructors() {
    unsafe { __wasm_call_ctors() }
}
