# steps

Design one quasi-direct-drive actuator from a loaded operating point, a peak torque and a size limit. Inspect the custom motor and transmission in 3D, change the parts, compare cost and run a local dynamometer simulation. The macOS and WebAssembly builds share the same Rust simulation and Bevy 0.20.1 scene.

![Graphite workspace with the planetary actuator sectioned at 44%](docs/evidence/magnet-cutaway.png)

**This is a design prototype.** Performance, clearances, component loads and costs are estimates. An in-range result means the implemented checks passed. Validate against hardware before relying on a design.

## Run on macOS

The first verified platform is Apple Silicon, macOS 27.3, with Xcode command line tools and Rust 1.100.1. The first source build needs Cargo dependencies. The running application includes the catalog, fonts and component models. No server, external solver or asset authoring software is required.

```sh
cargo run --locked --release -p steps
cargo run --locked --release -p steps -- examples/cycloidal.steps
```

For development use `cargo run --locked -p steps`. Add `--offline` after dependencies are cached. Run `scripts/package-mac.sh` to generate the locally signed `dist/steps.app`. The Mac ZIP and bundle are local build products. Public signing and notarization are pending.

## Build and host the web app

Use Rust with the WebAssembly target, Trunk, Python 3 and the `zip` command. From the repository root, run

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk --version 0.22.2
./scripts/package-web.sh
python3 -m http.server 8080 --bind 127.0.0.1 --directory dist/web
```

Open [localhost:8080](http://localhost:8080/) in a browser with WebGL 2 enabled. For a development server with automatic rebuilds, run `trunk serve` instead of packaging. The first build may download matching wasm-bindgen and wasm-opt tools. [View the packaged app in Chrome](docs/evidence/web.png).

Publish **the contents of `dist/web/`** or extract `dist/steps-web.zip` into the directory you want to serve. Keep `index.html`, the generated JavaScript, WebAssembly, `snippets/` and other assets together. The paths are relative, so a root URL or a subdirectory such as `/steps/` works. Serve over HTTPS with `application/wasm` for `.wasm` and a JavaScript MIME type for `.js`. Enable Brotli or gzip for faster loading. Opening the HTML directly from disk won't work.

Designs and simulations stay in the browser. **Open** reads a local `.steps` file. **Download** and **Download as…** save a copy through the browser. Keep a downloaded copy before leaving the page. The web build runs on one thread, so a large design search can briefly pause interaction. It uses point lights for fill and omits compute-based ambient occlusion. The native build retains its background compute pool, rendering settings and filesystem access.

## Try a design

The workspace opens in **Design** with a 44% cutaway. Select a component to highlight it, then click the selected row or the sliders beside **Assembly** to edit it. Use **Design targets** below the list to change requirements. The sun or moon in the footer toggles Graphite and Paper. Below 820 points, [the inspector moves under the view](docs/evidence/graphite-stack.png). Scroll down to reach it on shorter displays.

1. In **Design targets**, enter minimum continuous torque at the requested output speed, minimum peak torque and maximum diameter and thickness. Peak rises with continuous torque if needed. Click a value to type or drag it. Drag the point on the torque–speed chart to change both operating targets. The settings icon opens assumptions, design locks and automatic search.
2. Use **Plan** to check the actual diameter against the dashed limit. Click a gear to inspect it. The status strip below the chart opens a summary of the predicted performance and any unmet targets.
3. **Compare** shows the leading prediction for each available family. Select a row to apply that design. **All candidates** opens the full shortlist. Editing requirements in **Design targets** also starts a search after a short pause by default. This automatic search applies the best qualifying design. If none qualify, it preserves the current assembly. Use [Auto-fix](docs/evidence/graphite-auto-fix.png) in the status strip to solve a failing design or review the last unsuccessful solve. It respects locks and operating conditions. Any proposed change to your requirements needs **Apply alternative**. Undo reverses that change and the design together.
4. Open **Design** or select a mesh in **Gears**, **Motor**, **Housing**, **Cutaway** or **Explode**. In **Explode**, adjust **Spread** from 0% (installed) to 100% (maximum spacing). In [**Cutaway**](docs/evidence/magnet-cutaway.png), adjust **Cut depth** from 10% to 90% of the housing diameter. Press Space to watch the magnets rotate with the shaft. A small dot on one magnet helps track rotation. To inspect the windings underneath, click **Magnets** twice in Assembly and choose **Hide**. Drag either slider or type a percentage. These are inspection settings and leave the build dimensions unchanged. Use the assembly tree below the component settings to change groups. The back arrow returns to the assembly list.
5. Open [Parts](docs/evidence/graphite-bom.png) for **Buy**, **Make** and **Labor + misc.** Within each group, lines show the part’s role, specifications, quantity and extended price per actuator. Expand a part to copy its specifications, inspect it or edit a purchased price. Wire uses metres. **Review manufacturing** opens process notes, tolerance and batch quantity.
6. **Evaluate** runs the actuator and opens [3D playback](docs/evidence/graphite-playback.png). Choose **Steady**, **Peak** or **Motion** and a quantity to plot. Scrub the graph or timeline. The steady replay compresses the warmup. Use **Simulation** in the footer to revisit a run. At narrow widths, click the view hint in the footer for playback and camera controls.
7. Click the filename at top left to open the project menu. Choose **Save as** to create your own `.steps` file. Keep the example files unchanged for reproducibility checks.

| Control | Effect |
| --- | --- |
| Drag in Plan | Pan the drawing |
| Drag in 3D, Shift-drag, scroll or pinch | Orbit, pan, zoom. In the stacked layout, use pinch or the zoom buttons while scrolling moves the workspace. |
| R or right-click → Orbit | Start or stop an automatic orbit |
| F, Fit or double-click the view | Reset orientation and frame the assembly |
| Right-click → Front view | Look down the output axis |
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
