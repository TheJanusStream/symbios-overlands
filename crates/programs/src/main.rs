//! Symbios Overlands - binary entry point.
//!
//! All engine wiring lives in the library crate ([`symbios_overlands`]); this
//! binary is a shim that hands the game its vehicles and control to [`symbios_overlands::run`].
//! Keeping the binary thin lets integration tests in `tests/` reuse the
//! library's public API directly.
//!
//! It does one thing of its own first, in the browser: it runs the start-up
//! constructors by hand, so that they run once - see [`run_constructors`].

fn main() {
    #[cfg(target_arch = "wasm32")]
    run_constructors();
    symbios_overlands::vehicles::install(&overlands_vehicles::BODIES);
    overlands_records::catalogue::install(&overlands_catalogue::CATALOGUE);
    overlands_records::worlds::install(&overlands_worlds::WORLDS);
    symbios_overlands::run();
}

/// Run the module's constructors, here and nowhere else (#2064).
///
/// `bevy_reflect`'s type registration leaves about a thousand small functions
/// that must run once at start-up. When nothing in the module calls
/// `__wasm_call_ctors`, wasm-ld takes the module for a "command" - a program
/// called once and thrown away - and puts a call to all of them at the top of
/// EVERY export. A page calls into those exports all the time: each object
/// handed from JavaScript to the program allocates its slot through one, which
/// is several times a draw call. Measured on 2026-12-24, one still frame in
/// atrium's world on WebGPU: 95 ms with the wrappers, 17 ms without. One call
/// from code an export reaches is what tells the linker otherwise.
///
/// Bevy makes this very call when an app asks for its automatic registration;
/// this one does not (#1576), but the functions are still linked in.
/// `scripts/wasm_exports.mjs` fails a deploy whose exports are wrapped again.
#[cfg(target_arch = "wasm32")]
fn run_constructors() {
    unsafe extern "C" {
        fn __wasm_call_ctors();
    }
    // SAFETY: the linker makes this function in every wasm module, with this
    // signature. It is called once, first thing in `main`, before anything
    // reads what the constructors fill in; they only add to lists of their own.
    unsafe { __wasm_call_ctors() }
}
