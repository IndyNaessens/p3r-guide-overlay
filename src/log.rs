use std::env;
use std::fmt::Display;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};

pub fn record_startup() {
    let version = env!("CARGO_PKG_VERSION");
    let pid = std::process::id();

    write(format_args!("P3RGuide {version} initialized; pid={pid}"));
}

pub fn write(message: impl Display) {
    // Diagnostics are optional when the game directory is read-only.
    if let Ok(mut log) = open_log() {
        let _ = writeln!(log, "{message}");
    }
}

fn open_log() -> io::Result<File> {
    let game = env::current_exe()?;
    let log_path = game.with_file_name("P3RGuide.log");

    OpenOptions::new().create(true).append(true).open(log_path)
}
