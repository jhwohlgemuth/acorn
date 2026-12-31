#![allow(missing_docs)]
// Documentation: https://doc.rust-lang.org/cargo/reference/build-scripts.html
// Utility crate: https://github.com/richard-uk1/depgraph
use std::env;

/// Main thread stack in bytes, the usual size on Linux and macOS.
const STACK_SIZE: usize = 8 * 1024 * 1024;

fn main() {
    println!("cargo:rerun-if-changed=assets");
    // Windows gives a main thread 1 MiB, which a provider lookup can fill in a debug build.
    let environment = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let is_windows = env::var("CARGO_CFG_TARGET_OS").is_ok_and(|system| system == "windows");
    match (is_windows, environment.as_str()) {
        | (true, "msvc") => println!("cargo:rustc-link-arg-bins=/STACK:{STACK_SIZE}"),
        | (true, "gnu") => println!("cargo:rustc-link-arg-bins=-Wl,--stack,{STACK_SIZE}"),
        | _ => {}
    }
}
