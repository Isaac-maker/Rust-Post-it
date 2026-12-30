#![cfg_attr(not(test), windows_subsystem = "windows")]

mod storage;

#[cfg(windows)]
mod app;

#[cfg(windows)]
fn main() {
    app::run();
}

#[cfg(not(windows))]
fn main() {
    let _ = storage::parse(&storage::serialize(&[]));
    eprintln!("Este programa solo funciona en Windows.");
}
