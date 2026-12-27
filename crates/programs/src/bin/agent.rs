//! Thin entry point for the agent client (#1413). All logic lives in
//! [`overlands_agent`]. Unix-only; on every other target, the wasm deploy
//! among them, this is a stub.

#[cfg(unix)]
fn main() -> std::process::ExitCode {
    symbios_overlands::vehicles::install(&overlands_vehicles::BODIES);
    overlands_records::catalogue::install(&overlands_catalogue::CATALOGUE);
    overlands_records::worlds::install(&overlands_worlds::WORLDS);
    overlands_agent::run()
}

#[cfg(not(unix))]
fn main() {
    eprintln!("the agent client runs on Unix-like systems only; nothing to do here");
}
