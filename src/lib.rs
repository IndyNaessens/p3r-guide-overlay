#![cfg(windows)]

mod calendar;
mod dx12;
mod game;
mod guide;
mod log;
mod memory;
mod overlay;
mod panel;
mod theme;

use std::panic;
use std::sync::Once;

static PLUGIN_INIT: Once = Once::new();

/// Ultimate ASI Loader calls this after loading the plugin.
// SAFETY: This library exports InitializeASI exactly once, with the C ABI
// and the no-argument, void signature required by Ultimate ASI Loader.
#[unsafe(export_name = "InitializeASI")]
pub extern "C" fn initialize_asi() {
    // Contain unwinding Rust panics at the plugin boundary.
    let _ = panic::catch_unwind(|| PLUGIN_INIT.call_once(start_plugin));
}

fn start_plugin() {
    log::record_startup();
    dx12::install_hooks_in_background();
}
