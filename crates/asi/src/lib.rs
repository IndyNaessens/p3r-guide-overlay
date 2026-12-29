#![cfg(windows)]

use std::env;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::panic;
use std::sync::Once;

const VERSION: &str = env!("CARGO_PKG_VERSION");

static INIT: Once = Once::new();

/// Ultimate ASI Loader calls this after loading the plugin.
// SAFETY: This library exports InitializeASI exactly once, with the C ABI and the no-argument, void signature required by Ultimate ASI Loader.
#[unsafe(export_name = "InitializeASI")]
pub extern "C" fn initialize_asi() {
    // Contain unwinding Rust panics at the plugin boundary.
    let _ = panic::catch_unwind(|| {
        INIT.call_once(initialize);
    });
}

fn initialize() {
    // A log file may be unwritable. Allow the game to continue in that case.
    let _ = log_startup();
}

fn log_startup() -> io::Result<()> {
    // The plugin is installed beside P3R.exe.
    let game = env::current_exe()?;
    let log_path = game.with_file_name("P3RGuide.log");

    let mut log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)?;

    let pid = std::process::id();

    writeln!(log, "P3RGuide {VERSION} initialized; pid={pid}")
}
