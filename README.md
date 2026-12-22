# TacticPad Rust

A new, standalone football tactics board written in Rust. It is developed alongside the supplied `TacticPad.exe`; it does not patch or depend on that binary, copy its code, or include a trial, account check, or license gate.

![TacticPad Rust preview](assets/tacticpad-preview.jpg)

## Included in the first build

- Two teams, each with eleven starting players and seven reserves.
- One `Apply teams` button commits edits from both team panels to the board.
- About window with an in-app guide to the features and controls.
- Editable team names, coaches, player names, shirt numbers, formation labels, and per-team black/white token number and outline colors.
- Draggable player tokens, double-click-to-return-to-Select, an in-memory position checkpoint, reset-to-checkpoint and default-layout actions, arrows, freehand lines, text notes, and drawing undo/redo.
- Circle and jersey player-token shapes.
- Full-screen pitch view with an F11 toggle.
- Starting-player substitutions from the reserve list, with the incoming player taking the outgoing player's field position.
- Yellow and red card markers for starters; red-card players are removed from the field and remain listed for substitution.
- Match date, free-form time (including a WITA suffix), stadium, team colors, field color, and drawing color.
- Optional user-selected PNG/JPEG team logos, embedded in the project file.
- Custom TacticPad app icon embedded in the Windows executable and shown in the window title bar.
- Local JSON project open/save and sample demo rosters.

Formation is saved as descriptive text; it does not reposition players automatically. The initial roster layout is a 4-3-3-like arrangement and can be changed directly on the field.
`Set position` stores the current player positions in memory; `Reset positions` restores that checkpoint. `Default positions` moves tokens to the app's starting layout without changing the saved checkpoint.

## Build

```powershell
cargo build --release
```

The executable is `target/release/TacticPadRust.exe`.

## Project file

Projects use JSON with `format_version: 1`. Logo bytes are base64-embedded so the project does not depend on the original image path. The executable remains usable offline; its runtime has no license or trial service.

## Reconstruction limits

The supplied executable is a 32-bit native Delphi/VCL PE. Its launch did not expose a visible window in the inspection environment. The form resources statically identify the board, team editor, roster, reserve, match, and drawing controls, but the behavior of the original event handlers could not be observed. This app is an independent implementation of the user-approved feature outline, not a claim of byte-for-byte or complete behavioral equivalence.
