//! Thin entry point for the headless render tool. All logic lives in
//! [`overlands_render`]. Native-only; the web deploy builds this package to
//! wasm, where this is a stub.

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    symbios_overlands::vehicles::install(&overlands_vehicles::BODIES);
    overlands_records::catalogue::install(&overlands_catalogue::CATALOGUE);
    overlands_records::worlds::install(&overlands_worlds::WORLDS);
    overlands_render::run();
}

#[cfg(target_arch = "wasm32")]
fn main() {
    eprintln!("render harness is native-only; nothing to do on wasm");
}
