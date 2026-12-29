# P3R Guide Overlay

Build a lightweight, offline Rust overlay that shows today's walkthrough
instructions in Persona 3 Reload. Read the date and time from the running game.
Develop in Debian on WSL2, test on Windows Steam, then validate the final build
on Steam Deck under Proton.

## Workflow

- Check `git status -suall` before editing. Preserve existing work.
- If `research/` exists, read the relevant parts of `PLAN.md` and
  `DEVELOPMENT.md`. Review `OPEN_QUESTIONS.md` at each phase boundary.
  Record decisions locally and give deferred questions a review point.
- Work on a phase branch. Make one small, focused change at a time.
  Explain trade-offs plainly and challenge assumptions when evidence warrants it.
- Leave all changes unstaged for review in VS Code, including new files.
  Wait for explicit approval before each commit. Stage only reviewed changes.
- Get explicit approval before merging, squashing, rebasing or pushing.
  Keep independently useful commits separate.
- Keep the README short. Keep `research/`, game files, guide data, binaries
  and logs out of Git. Include `Cargo.lock` when dependencies change.

## Simplicity check before every review

Read the full change from the caller's perspective, including new files.
Repeat after revisions. Fix issues and rerun affected checks before handing it over.

1. Can someone follow the intent from names and the order of the steps alone?
   Use descriptive names, short functions and whitespace between logical steps.
   Comment on reasons and assumptions that the code cannot express.
2. Does each module have one clear responsibility? Keep one crate in `crates/asi`.
   Extract helpers when they clarify the caller or remove real duplication.
3. What current problem does each abstraction, dependency, check or fallback
   solve? Remove speculative ones. Prefer a simple unavailable state for
   recoverable failures. Preserve checks that protect memory and game stability.
4. Can the overlay reuse work between frames? Read the calendar directly
   when a refresh is due. Measure frame times before adding concurrency.
   Keep blocking waits, parsing, file I/O and logging out of rendering.

Tell the user what changed, why, what passed and what remains unverified.
End each review request with **Simplicity check:** followed by what you
simplified or why the remaining complexity is necessary.

## Rust and game boundaries

- Check the [Persona 3 Reload wiki](https://megamitensei.fandom.com/wiki/Persona_3_Reload)
  when unsure about gameplay. Verify guide headings against the walkthrough
  and raw calendar values against the in-game HUD.
- Use stable Rust 2024, workspace lints and the standard library where practical.
  Use `Result` or `Option` with `?`. Avoid `unwrap()` and `expect()` in the plugin.
- Keep unsafe operations narrow. Justify every unsafe block, attribute and
  implementation with `// SAFETY:`. Contain unwinding panics at FFI boundaries.
- Limit hooks to rendering. Never modify gameplay, write game state, access
  saves, automate input, manipulate achievements or interfere with DRM.
- Refresh immediately when entering or resuming visible live mode, then every
  three seconds. Stop polling while hidden or browsing. Never label stale data
  as current. An unknown time can still show the whole day's guide.

## Verification

- Run `cargo fmt --all --check`. Use the README's WSL environment and compiler
  flags for both the release build and `cargo xwin clippy --locked --workspace
  --all-targets --target x86_64-pc-windows-msvc -- -D warnings`.
  Native Linux checks skip Windows-only code.
- Use temporary fuzzing or exhaustive checks for isolated logic. Remove the
  harness afterward. Do not add permanent unit tests.
- Verify integration in the game. Close it before replacing the plugin,
  preserve a rollback copy and leave original game files untouched.
  Confirm visible behavior and clean shutdown. Measure frame times before
  claiming a performance improvement.
