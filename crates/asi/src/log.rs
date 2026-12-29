use std::env;
use std::fs::OpenOptions;
use std::io::{self, Write};

pub fn startup() {
    let version = env!("CARGO_PKG_VERSION");
    let pid = std::process::id();

    write(format!("P3RGuide {version} initialized; pid={pid}"));
}

pub fn write(message: impl AsRef<str>) {
    // Diagnostics are optional when the game directory is read-only.
    let _ = append(message.as_ref());
}

fn append(message: &str) -> io::Result<()> {
    let game = env::current_exe()?;
    let log_path = game.with_file_name("P3RGuide.log");

    let mut log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)?;

    writeln!(log, "{message}")
}
