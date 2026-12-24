# First pass · 24 December 2026

All ten implementation phases have a runnable path. See the [handoff](handoff.md) for the full verification record, review items and limitations. The user clarified that the entire 3D mechanism and simulation playback belong in Bevy. Leng informed only control design and interaction.

| Phase | Implementation and check |
| --- | --- |
| 01 · Workspace | Initialized a local Git and Cargo workspace with two Rust packages, pinned Bevy 0.20.1, lockfile, examples, [plan](plan.md), [guide](engineering.md) and [goal prompt](goal.md). Built and ran debug and release on Apple Silicon. |
| 02 · Project | Five unit-labelled inputs, advanced settings, locks, local JSON snapshots and edit history. Tested numeric entry, undo, redo and [native reopen](evidence/reopened.png). The separate shaft-power check gives 314.159 W at 10 N·m and 300 rpm. |
| 03 · Catalog | Created [19 catalog entries](../assets/catalog/parts.json), 16 Sculta models, strict topology reports and [four-view previews](../authoring/parts). Verified a bearing swap, alternate gear source and unpriced custom board. |
| 04 · Motor | Generated wound stator, magnets, rotor, housing and supports. Replaced representative windings with a strand routing calculation. Checked [motor view](evidence/motor.png), winding factors, termination convention and turn sensitivity. |
| 05 · Planetary | Implemented ring, planets, sun, carrier and shaft motion. Added thread lands and recessed screw heads. The 18/36/90 example gives +1 turn for six input turns and a minimum 0.055 mm nominal mesh gap. |
| 06 · Cycloidal | Implemented eccentric, profiled disc, rollers, bearings and output pins. The six-lobe example gives −1 turn, with a 0.079 mm minimum sampled gap. Lifted the retainer in [Gearing](evidence/mid.png) to show the contour. |
| 07 · Simulation | Continuous equilibrium, warm pulse and two-second motion trace. Added [synchronized playback](evidence/heating.png), limits, thermal sensitivity and separate energy checks. Repeated both examples at half step. |
| 08 · Formulator | Sampled both families, refined leaders, verified the frontier and included cost and efficiency alternatives. Identical requests reproduced the ranking. The [locked example](../examples/locked-miss.steps) missed by 51.60 mm and recovered at the original diameter. |
| 09 · Native workspace | [Three interaction studies](../.leng/studies.png), then the working [early deck](evidence/early-deck.png) and [final layout](evidence/workspace.png). Checked three window sizes, part selection, [isolation](evidence/bearing.png), [explosion](evidence/exploded.png), [orbit](evidence/orbit.png) and [stale plots](evidence/stale.png). Fixed blocking native dialogs with asynchronous main-thread sheets. |
| 10 · Delivery | Passed formatting, Clippy and four focused tests. Recorded [release results](evidence/engineering.txt). Built the Mac bundle, verified the ZIP after extraction, then [opened an example away from the source tree](evidence/archive.png). |

The engineering library predicts performance from the design. Manufacturing and physical validation remain open as detailed in the [owner review](handoff.md). The local review package has no configured publishing destination.
