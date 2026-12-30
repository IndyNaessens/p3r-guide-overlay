# Persona 3 Reload Guide Overlay

See today’s activities and dialogue choices without leaving the game.
The overlay follows the in-game calendar and displays the current section of
[aqiu384’s All Voiced Events walkthrough](https://aqiu384.github.io/megaten-database/p3r/ave-walkthrough.html).
It works offline and never reads your saves. If you’ve taken a different route,
your Social Link ranks may differ from the guide’s.

**Steam base game only.**

[Installation](#installation) · [Controls](#controls) · [Uninstall](#uninstall) · [Build from source](#build-from-source) · [Credits](#credits)

![May 3, Daytime: the guide shows TV shopping and Hierophant dialogue choices alongside the matching in-game calendar.](docs/daytime.png)

*On May 3, the guide shows which answers to pick for Hierophant Rank 3.
It switches to Evening automatically. Press **F2** to see the whole day.*

## Installation

**Close the game first.** Use the same command to install or update to the latest release. It replaces `P3RGuide.asi` and `dsound.dll`. Back up existing copies first if you use other mods.

### Windows

Open **Start**, type **PowerShell** and open **Windows PowerShell**. Paste this command and press Enter:

```powershell
irm https://raw.githubusercontent.com/IndyNaessens/p3r-guide-overlay/main/scripts/install.ps1 | iex
```

[View PowerShell script](scripts/install.ps1)

Once installed, launch the game, load a save and press **F1**.

> Windows Smart App Control may block the unsigned plugin with error `4551`.

### Steam Deck and Linux

Switch to Desktop Mode and open **Konsole** (or your Linux terminal). Paste this command and press Enter:

```bash
curl -fsSL https://raw.githubusercontent.com/IndyNaessens/p3r-guide-overlay/main/scripts/install.sh | bash
```

[View Bash script](scripts/install.sh)

In Steam, open **Persona 3 Reload → Properties → General → Launch Options** and paste:

```text
WINEDLLOVERRIDES="dsound=n,b" %command%
```

<details>
<summary>Already have launch options? Combine them like this.</summary>

Save a copy and use the first case that applies:

- **Existing `WINEDLLOVERRIDES`:** Add `;dsound=n,b` inside the closing quote. If `dsound` is already listed, check which loader uses it before changing it.
- If they contain `%command%`, put `WINEDLLOVERRIDES="dsound=n,b"` and a space at the start. Use `%command%` only once.
- If they contain only game arguments, put the full line above before those arguments.

</details>

On Steam Deck, open **Controller Settings → Edit Layout** in Gaming Mode.
Map **L4** to **F1**, load a save and press **L4** to show the guide.
See [Controls](#controls) for the other buttons.

![Persona 3 Reload on Steam Deck with the May 3 Daytime guide open in the upper left and the matching calendar in the upper right.](docs/steam-deck.jpg)

<details>
<summary>Manual installation</summary>

Download `P3RGuide.zip` from [Releases](https://github.com/IndyNaessens/p3r-guide-overlay/releases).
In Steam, right-click **Persona 3 Reload → Manage → Browse local files**.
Extract the ZIP into `P3R/Binaries/Win64` beside `P3R.exe`.

</details>

## Controls

| Action | Keyboard | Suggested Deck binding |
|---|---|---|
| Show or hide the guide | F1 | L4 |
| Switch between the current section and the full day | F2 | R4 |
| Scroll up / down (hold to repeat) | F3 / F4 | L5 / R5 |

**F2** is available when the current section matches and the day has other sections.
If no section matches the current time, the guide shows the whole day.

## Uninstall

1. Close the game. In Steam, right-click **Persona 3 Reload → Manage → Browse local files**.
2. Open `P3R/Binaries/Win64` and remove `P3RGuide.asi`, `P3RGuide.log` and the `P3RGuide-Licenses` folder if present.
3. Restore your previous `dsound.dll` from backup. If you added it only for this overlay, remove it.
4. On Steam Deck or Linux, restore your previous **Properties → General → Launch Options**.

## Build from source

<details>
<summary>Show build instructions (Debian on WSL2)</summary>

Clone this repository or use **Code → Download ZIP** and extract it. In Debian
on WSL2, open the repository folder containing `Cargo.toml`. Download the
walkthrough and [Lato](data/Lato-OFL.txt) fonts once. The build embeds both in the plugin.

```sh
curl -fsSL --create-dirs -o data/ave.md https://raw.githubusercontent.com/aqiu384/megaten-database/47f049ba78094bce4173b5bd0e9f34cea4657c8b/docs/p3r/ave-walkthrough.md
curl -fsSL --create-dirs -o 'data/Lato-#1.ttf' 'https://raw.githubusercontent.com/google/fonts/f3b885d5590e307e02542f1a724cec55d567fdaa/ofl/lato/Lato-{Regular,Bold}.ttf'
```

With rustup, LLVM, Clang, LLD and [cargo-xwin](https://github.com/rust-cross/cargo-xwin) installed:

```sh
export PATH="$(dirname "$(clang -print-prog-name=llvm-ar)"):$PATH"
headers="-nobuiltininc -I$(clang -print-resource-dir)/include"
XWIN_CROSS_COMPILER=clang CFLAGS="$headers" CXXFLAGS="$headers -D_CRT_USE_BUILTIN_OFFSETOF" \
cargo xwin build --locked --release --target x86_64-pc-windows-msvc
cp target/x86_64-pc-windows-msvc/release/p3r_guide_asi.dll P3RGuide.asi
```

Run `explorer.exe .` in the same terminal to find `P3RGuide.asi` in Windows
File Explorer. Follow the manual installation instructions, then replace the bundled `P3RGuide.asi` with your build.

</details>

## Credits

Thank you to the authors and maintainers whose work made this overlay possible.

- **Walkthrough:** [aqiu384](https://github.com/aqiu384/megaten-database) wrote the All Voiced Events guide shown in the overlay.
- **Plugin loading:** [ThirteenAG’s Ultimate ASI Loader](https://github.com/ThirteenAG/Ultimate-ASI-Loader) loads the plugin when the game starts.
- **Rendering:** [hudhook](https://github.com/veeenu/hudhook) draws the overlay in DirectX 12 using [Dear ImGui](https://github.com/ocornut/imgui) and its [Rust bindings](https://github.com/imgui-rs/imgui-rs).
- **Build tools:** [Rust](https://github.com/rust-lang/rust), [cargo-xwin](https://github.com/rust-cross/cargo-xwin) and [LLVM](https://github.com/llvm/llvm-project) let us build the Windows plugin on Linux.
- **Typography:** Łukasz Dziedzic designed [Lato](https://github.com/google/fonts/tree/main/ofl/lato), the typeface used throughout the panel.
- **Modding references:** [p3rpc.nativetypes](https://github.com/rirurin/p3rpc.nativetypes) and [Arcana](https://github.com/ChipsAhoiMcCoy/arcana) helped us interpret the game calendar. [P3RFix](https://github.com/Lyall/P3RFix) documented the Proton launch option.
