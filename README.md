# P3R Guide Overlay

A Steam Deck mod for Persona 3 Reload that will show the current in-game day's
instructions from [aqiu384's All Voiced Events walkthrough](https://aqiu384.github.io/megaten-database/p3r/ave-walkthrough.html).

**In development:** Press F1 to hide or show the test panel.

## Build from WSL2

With rustup, LLVM, Clang, LLD and [cargo-xwin](https://github.com/rust-cross/cargo-xwin) installed:

```sh
export PATH="$(dirname "$(clang -print-prog-name=llvm-ar)"):$PATH"
headers="-nobuiltininc -I$(clang -print-resource-dir)/include"
XWIN_CROSS_COMPILER=clang CFLAGS="$headers" CXXFLAGS="$headers -D_CRT_USE_BUILTIN_OFFSETOF" \
cargo xwin build --locked --release --target x86_64-pc-windows-msvc -p p3r-guide-asi
cp target/x86_64-pc-windows-msvc/release/p3r_guide_asi.dll P3RGuide.asi
```
