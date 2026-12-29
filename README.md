# P3R Guide Overlay

A planned in-game companion for Persona 3 Reload on Steam Deck. It will follow
the live game calendar and show the current day from
[aqiu384's All Voiced Events walkthrough](https://aqiu384.github.io/megaten-database/p3r/ave-walkthrough.html)
in a compact reminder or an expanded, scrollable panel.

**Status:** Planning. The first milestone is verifying that Ultimate ASI Loader
loads `P3RGuide.asi` under Proton.

## Planned Cargo workspace

| Path | Responsibility | Build target |
| --- | --- | --- |
| `crates/asi/` | Plugin loading, live calendar access, rendering and input | Windows x64 |
| `crates/guide-core/` | Date conversion, guide model, lookup and view state | Linux and Windows |
| `xtask/` | Convert and validate the walkthrough at build time | Linux |
| `data/` | Local Markdown input and generated JSON | Ignored by Git |

Start with `crates/asi/`. Add `guide-core` when the overlay needs guide
entries, then `xtask` for the full walkthrough. Both depend on the same
guide model: `asi → guide-core ← xtask`.

Develop in Debian on WSL2. Run tests and the converter natively and use
`cargo xwin` for the plugin. Keep `Cargo.toml` and `Cargo.lock` at the
workspace root so all crates share dependency versions.
