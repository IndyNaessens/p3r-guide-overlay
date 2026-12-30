# Agent guidelines

## Before editing

- Run `git status -suall`. Preserve the user's changes and work on a phase branch.
- If `research/` exists, read the relevant parts of `PLAN.md` and `DEVELOPMENT.md`.
  Record decisions there. Review `OPEN_QUESTIONS.md` at phase boundaries and
  give deferred questions a review point.
- Keep each change focused. Explain trade-offs and flag assumptions that conflict
  with the code or observed gameplay.

## Writing code

- Keep one Rust crate. Use stable Rust 2024, the repository lints and the standard
  library where practical. Prefer `Option` or `Result` with `?` over `unwrap()` or
  `expect()` in the plugin.
- Give each module one responsibility. Use descriptive names and short functions.
  Extract helpers when they clarify the caller or remove real duplication.
  Comment on assumptions and reasons the code cannot express.
- Keep unsafe operations narrow. Explain every unsafe block, attribute and
  implementation with `// SAFETY:`. Contain unwinding panics at FFI boundaries.
- Keep the overlay offline. Hook only rendering. Read the calendar without writing
  game state, accessing saves, automating input, changing gameplay or achievements,
  or interfering with DRM.
- Refresh the calendar directly when the guide opens or resumes, then every three
  seconds while visible. Stop polling while hidden. Never show stale readings as
  current. Show the whole day when only the time is unknown.
- Reuse prepared content across frames. Keep blocking waits, parsing, file I/O and
  logging out of rendering. Measure frame times before adding concurrency or
  claiming a performance improvement.

## Verification

- Run `cargo fmt --all --check`. In Debian on WSL2, use the README's compiler
  environment for the locked Windows release build and for
  `cargo xwin clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`.
  Native Linux checks skip Windows-only code.
- Use temporary exhaustive checks or fuzzing for isolated logic. Remove the
  harness afterward. Do not add permanent unit tests.
- Check guide headings against the walkthrough and raw calendar values against
  the in-game HUD. Consult the [game wiki](https://megamitensei.fandom.com/wiki/Persona_3_Reload)
  when unsure about gameplay.
- Test integration on Windows Steam before Steam Deck under Proton. Close the game
  before replacing the plugin, keep a rollback copy and leave original game files
  untouched. Verify visible behavior and clean shutdown.

## Review and Git

- Read the full change, including new files, from the caller's perspective.
  Remove unnecessary checks, dependencies and abstractions. Keep safeguards for
  memory and game stability. Repeat the review and affected checks after edits.
- Keep the README short. Keep `research/`, game files, guide data, binaries and
  logs out of Git. Include `Cargo.lock` when dependencies change.
- Leave changes unstaged for review in VS Code. Get explicit approval for each
  commit and before merging, squashing, rebasing or pushing. Stage only reviewed
  changes and keep independently useful commits separate.
- Report what changed, why, what passed and what remains unverified. End review
  requests with **Simplicity check:** and explain what you simplified or why
  the remaining complexity is necessary.
