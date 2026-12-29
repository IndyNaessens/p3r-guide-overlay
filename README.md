# P3R Guide Overlay

A Steam Deck mod for Persona 3 Reload that shows the current in-game day's
instructions from [aqiu384's All Voiced Events walkthrough](https://aqiu384.github.io/megaten-database/p3r/ave-walkthrough.html).

**In development:** Press F1 to show or hide the guide. Scroll with F3 and F4.

## Build from WSL2

Download the pinned guide once. The build embeds it for offline use.

```sh
curl -fsSL --create-dirs -o data/ave.md https://raw.githubusercontent.com/aqiu384/megaten-database/47f049ba78094bce4173b5bd0e9f34cea4657c8b/docs/p3r/ave-walkthrough.md
```

With rustup, LLVM, Clang, LLD and [cargo-xwin](https://github.com/rust-cross/cargo-xwin) installed:

```sh
export PATH="$(dirname "$(clang -print-prog-name=llvm-ar)"):$PATH"
headers="-nobuiltininc -I$(clang -print-resource-dir)/include"
XWIN_CROSS_COMPILER=clang CFLAGS="$headers" CXXFLAGS="$headers -D_CRT_USE_BUILTIN_OFFSETOF" \
cargo xwin build --locked --release --target x86_64-pc-windows-msvc -p p3r-guide-asi
cp target/x86_64-pc-windows-msvc/release/p3r_guide_asi.dll P3RGuide.asi
```
