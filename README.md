# P3R Guide Overlay

A Steam Deck mod for Persona 3 Reload that will show the current in-game day's
instructions from [aqiu384's All Voiced Events walkthrough](https://aqiu384.github.io/megaten-database/p3r/ave-walkthrough.html).

**In development:** The plugin currently logs startup only.

## Build from WSL2

With rustup, Clang, LLD and [cargo-xwin](https://github.com/rust-cross/cargo-xwin) installed:

```sh
XWIN_CROSS_COMPILER=clang cargo xwin build --locked --release --target x86_64-pc-windows-msvc -p p3r-guide-asi
cp target/x86_64-pc-windows-msvc/release/p3r_guide_asi.dll P3RGuide.asi
```
