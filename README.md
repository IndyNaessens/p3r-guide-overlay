# P3R Guide Overlay

A Steam Deck mod for Persona 3 Reload that shows the current in-game day's
instructions from [aqiu384's All Voiced Events walkthrough](https://aqiu384.github.io/megaten-database/p3r/ave-walkthrough.html).

F1 shows or hides the guide. F2 switches between the current section and the
full day. Scroll with F3 and F4. Uncertain times show the full day.

## Build from WSL2

Download the guide and [Lato](data/Lato-OFL.txt) once. The build embeds both for offline use.

```sh
curl -fsSL --create-dirs -o data/ave.md https://raw.githubusercontent.com/aqiu384/megaten-database/47f049ba78094bce4173b5bd0e9f34cea4657c8b/docs/p3r/ave-walkthrough.md
curl -fsSL --create-dirs -o 'data/Lato-#1.ttf' 'https://raw.githubusercontent.com/google/fonts/f3b885d5590e307e02542f1a724cec55d567fdaa/ofl/lato/Lato-{Regular,Bold}.ttf'
```

With rustup, LLVM, Clang, LLD and [cargo-xwin](https://github.com/rust-cross/cargo-xwin) installed:

```sh
export PATH="$(dirname "$(clang -print-prog-name=llvm-ar)"):$PATH"
headers="-nobuiltininc -I$(clang -print-resource-dir)/include"
XWIN_CROSS_COMPILER=clang CFLAGS="$headers" CXXFLAGS="$headers -D_CRT_USE_BUILTIN_OFFSETOF" \
cargo xwin build --locked --release --target x86_64-pc-windows-msvc -p p3r-guide-asi
cp target/x86_64-pc-windows-msvc/release/p3r_guide_asi.dll P3RGuide.asi
```
