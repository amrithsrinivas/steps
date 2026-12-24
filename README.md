# steps

Design one quasi-direct-drive actuator from a loaded operating point, a peak torque and a size limit. Inspect the custom motor and transmission in 3D, change the parts, compare cost and run a local dynamometer simulation. The native application uses Rust and Bevy 0.20.1.

![Planetary actuator and the five-field Spec Formulator](docs/evidence/workspace.png)

**This is a design prototype.** Performance, clearances, component loads and costs are estimates. An in-range result means the implemented checks passed. Validate against hardware before relying on a design.

## Run

The first verified platform is Apple Silicon, macOS 27.3, with Xcode command line tools and Rust 1.100.1. The first source build needs Cargo dependencies. The running application includes the catalog, fonts and component models. No server, external solver or asset authoring software is required.

```sh
cargo run --locked --release -p steps
cargo run --locked --release -p steps -- examples/cycloidal.steps
```

For development use `cargo run --locked -p steps`. Add `--offline` after dependencies are cached. Run `scripts/package-mac.sh` to generate the locally signed `dist/steps.app`. The Mac ZIP and bundle are local build products. Public signing and notarization are pending.

## Try a design

1. Start with 9 N·m peak, 3 N·m continuous at 180 rpm, 112 mm maximum diameter and 88 mm maximum thickness. Select **Find best design**. After editing a requirement, search also runs automatically after a short pause. Click a value to type and press Return, or drag it.
2. Pick a result. **Compare results** shows efficiency, continuous capacity per kilogram, size, mass and estimated cost. If none qualify, the current assembly stays in place. Inspect the shortfalls before changing the specification.
3. Click a mesh or open **Design**. The assembly tree is below the component settings. Change the winding, mechanism, board or bearings. Switch to **Motor** for the windings. **Explode** separates the stack. Lock a choice before searching again.
4. Open **Parts** to review source links, allowances and make-or-buy decisions. Select a line to edit a price or inspect that assembly group. Open **Review manufacturing** to see process notes.
5. Select **Run simulation**. Choose **Steady**, **Peak** or **Motion**, then choose the quantity to plot. Scrub either the graph or the bottom timeline. The 3D mechanism follows the selected time. The steady replay compresses the full warmup.
6. Choose **Save as** to create your own `.steps` file. Reopen it with **Open**. Keep example projects unchanged for the reproducibility checks.

| Control | Effect |
| --- | --- |
| Drag, Shift-drag, scroll or pinch | Orbit, pan, zoom |
| R or Orbit | Start or stop an automatic orbit |
| F, Fit or double-click the view | Reset orientation and frame the assembly |
| Front | Look down the output axis |
| Space, timeline, speed key | Play, seek, set replay speed |
| Escape | Cancel pending work, clear selection and restore hidden groups |
| ⌘Z, ⇧⌘Z | Undo and redo |
| ⌘O, ⌘S, ⇧⌘S | Open, save, save as |
| F8 | Save a PNG in the system temporary directory |

## Examples and review

- [Planetary](examples/planetary.steps) and [cycloidal](examples/cycloidal.steps) share the same requirements and 6:1 ratio.
- [Formulated](examples/formulated.steps) was saved from the live app after search. [Locked miss](examples/locked-miss.steps) deliberately limits diameter to 50 mm.
- [Walkthrough and handoff](docs/handoff.md) covers implementation choices, verification, unresolved engineering questions and suggested next work.
- [Engineering model](docs/model.md) describes equations and conventions. [Parts and provenance](docs/sources.md) distinguishes supplier facts from assumptions.
- [Implementation plan](docs/plan.md) · [Engineering guide](docs/engineering.md) · [Goal prompt](docs/goal.md) · [Phase record](docs/progress.md) · [Contributing](CONTRIBUTING.md)

## Verify

```sh
cargo fmt --all -- --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --locked
cargo run --locked --release -p steps-core --example evidence
```

The final command reads the example projects and prints [the engineering record](docs/evidence/engineering.txt). Timing varies. Run it from the repository root. Source licensing and third-party notice review remain open before publication.
