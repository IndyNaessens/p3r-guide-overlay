#![cfg(windows)]

pub mod calendar;
pub mod game;
mod guide;
mod log;
mod memory;
mod overlay;
mod renderer;

use std::panic;
use std::sync::Once;

static INIT: Once = Once::new();

/// Ultimate ASI Loader calls this after loading the plugin.
// SAFETY: This library exports InitializeASI exactly once, with the C ABI
// and the no-argument, void signature required by Ultimate ASI Loader.
#[unsafe(export_name = "InitializeASI")]
pub extern "C" fn initialize_asi() {
    // Contain unwinding Rust panics at the plugin boundary.
    let _ = panic::catch_unwind(|| INIT.call_once(initialize));
}

fn initialize() {
    log::startup();
    renderer::start();
}
