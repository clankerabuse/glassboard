#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod app;

#[cfg(windows)]
fn main() -> std::io::Result<()> {
    app::run()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Glassboard's native frontend is currently Windows-only.");
}
