# steps 0.1 · Owner review

**The first pass is runnable on Apple Silicon.** Open `dist/steps.app` from the project root or use `cargo run --locked --release -p steps`. The [quick start](../README.md) includes the controls. The build is a single-actuator design and simulation prototype. No results below represent measurements of a built actuator.

## A five-minute review

The app opens in [Graphite](evidence/magnet-cutaway.png) with an adjustable planetary cutaway. [Compact windows](evidence/graphite-compact.png) stack the inspector below the viewport. The [full stacked layout](evidence/graphite-stack.png) was captured with temporary UI scaling to fit the display. The layout uses the same controls at both widths. A sun or moon switches the finish. Older images below show previous designs.

1. On launch inspect the [planetary example](evidence/workspace.png). It asks for 9 N·m peak, 3 N·m at 180 rpm and a 112 × 88 mm envelope. Those were chosen to demonstrate both architectures in range. Under **Settings & locks** the default is 48 V, 25 °C still air with no mount conductance and a warm, one-second standstill pulse.
2. Choose [**Compare**](evidence/graphite-compare.png). Inspect either family before selecting a candidate to apply it. **All candidates** opens the detailed shortlist. [The comparison](evidence/comparison.png) shows a 6.33:1 planetary with an 18-slot, 20-pole, 10 mm stack, 22 turns and five parallel strands of AWG 24. The calculated envelope is 109.55 × 70.23 mm. It offers 4.91 N·m/kg and 84.48% efficiency at the request. A more efficient alternative reaches 86.21% at 4.11 N·m/kg. A cheaper one estimates $475.72 against the leader's $499.35 midpoint, with lower efficiency and density. Those cost ranges overlap substantially.
3. Pick a cycloidal alternative, then **Motor**. Inspect the [conductors](evidence/motor.png) or select Windings in Assembly and open the sliders. Change turns and observe the winding schedule, fit, mass and available performance. **Explode** separates the [axial stack](evidence/exploded.png) with a 0–100% spread control. [**Cutaway**](evidence/magnet-cutaway.png) sections the casing, rotor shell, ring support and carrier parallel to the shaft. Only the cover fasteners on the removed side disappear. The magnet array rotates with the shaft. A dark dot marks the first pole in Cutaway for visual tracking only. Select **Magnets** twice and choose **Hide** to expose the stator. Switch to **Housing** to restore the full assembly. Select a mesh to locate it in Assembly. Click the selected row to open the component editor. The tree selects functional groups, so all identical planets or bearing components may highlight together.
4. Select **Evaluate** and examine [Motion](evidence/motion.png), [Steady](evidence/heating.png) and **Peak**. The requested load arrives at 0.8 s in Motion. The sustained and peak tests impose speed. Play or scrub to see the same instant in Bevy. A design edit removes the trace and marks the previous run [stale](evidence/stale.png).
5. In [Parts](evidence/graphite-bom.png), expand a line for its role, standard, dimensions and price basis or process. The UI groups lines by sourcing method and subsystem. Original listing metadata remains in the project catalog for compatibility. Inspect [manufacturing notes](evidence/process.png). A warning directs the user to inspect the part. It does not by itself disqualify a candidate.
6. Use the filename menu for **Save as**, **New** and **Open**. The [reopened design](evidence/reopened.png) recreates the selected geometry and metrics, without another optimization. Try [the locked miss](../examples/locked-miss.steps) and run a search. Raising the limit to 112 mm recovers a match without releasing the motor lock.

## Where the code lives

The Drawing board interface uses Leng's control and interaction direction. The Plan view draws the reducer profiles and dimensions from the same model used by the Bevy 3D scene. Bevy handles the 3D assembly, lighting, ray selection and simulated motion. The solver is a reduced-order electromechanical and thermal calculation in Rust. It drives explicit kinematics. There is no 3D finite-element or rigid-body contact solver.

| File | Responsibility and extension point |
| --- | --- |
| [project.rs](../crates/steps-core/src/project.rs) | Requirements, assumptions, board profile, selected design, locks and catalog snapshot. JSON schema 1 carries a model identifier. Validate before accepting a project. Write a new file beside the destination, sync, then rename. |
| [drive.rs](../crates/steps-core/src/drive.rs) | Three-phase assignment, radial wire routing, magnetic circuit, winding constants, resistance, mass and inertia. This is the first place to introduce measured material curves. |
| [reducer.rs](../crates/steps-core/src/reducer.rs) | Common reducer model, allowed geometry, limits, motion transforms and analytic profiles. The family enum makes the two supported mechanisms explicit. A third family also needs corresponding search, BOM, UI and render branches. |
| [clearance.rs](../crates/steps-core/src/clearance.rs) | Nominal tooth, roller and output-hole clearances. Refines the smallest sampled separation and reports an input angle. |
| [assembly.rs](../crates/steps-core/src/assembly.rs) | Installed envelope and mass, thermal network, fit issues, manufacturing notes, catalog selection and cost lines. Group identifiers tie the tree, BOM and visible scene together. |
| [sim.rs](../crates/steps-core/src/sim.rs) | One operating-point function for current, voltage, mechanical and thermal limits. Fast equilibrium and capacity estimates feed search. A time integration checks shortlisted designs and powers the user run. |
| [search.rs](../crates/steps-core/src/search.rs) | Fixed-sequence sampling, local refinement, feasibility, per-family tradeoffs, deterministic ordering and trace verification. The search keeps customer locks and never externalizes the controller to win on size. |
| [main.rs](../crates/steps/src/main.rs) | Window, Bevy schedules, egui integration, close handling, project launch and screen capture. |
| [bench.rs](../crates/steps/src/bench.rs) | Working project, 64-entry undo history, redo, revision, cancellation, background tasks, selection, file sheets, playback and trace sampling. Workers receive cloned snapshots. Superseded jobs lose their result path and see a stop flag. Revision checks reject late data. |
| [mesh.rs](../crates/steps/src/mesh.rs) | Triangulation with holes, beveled rings, wire sweeps and embedded Sculta GLB import. Instances reuse handles. Visual tessellation is separate from mass. |
| [mesh/section.rs](../crates/steps/src/mesh/section.rs) | Clips indexed solids and fills the exposed section faces. The view reuses the original meshes when the cut is disabled. |
| [scene.rs](../crates/steps/src/scene.rs) | Orthographic studio, shadows and ambient occlusion, procedural mechanical solids, stock instances, ray casting, visibility, explode offsets and signed joint transforms. Geometry rebuilds on design changes. Camera and time changes update transforms. |
| [drawing.rs](../crates/steps/src/drawing.rs) | Front section, model-space profiles, component selection, dimension lines and target diameter overlay. |
| [ui.rs](../crates/steps/src/ui.rs), [style.rs](../crates/steps/src/style.rs) | Layout, interaction, status, controls and typography. The inspector scrolls independently of the 3D view. |
| [inspector.rs](../crates/steps/src/inspector.rs), [plots.rs](../crates/steps/src/plots.rs) | Formulation, comparisons, part edits, assumptions, cost and warnings, target overlays, linked time cursor, sensitivity and energy inspection. |
| [assets](../assets), [authoring](../authoring) | Embedded catalog, fonts and models, editable Sculta files and review renders. See [sources and rights](sources.md). |

The [model notes](model.md) give the electrical convention, equations, thermal tolerances, sampling budget, score and limits. The explicit engineering library keeps GUI frame rate out of the numerical time step. The controller profile captures geometry and ratings independently of a future firmware model.

## What was verified

The [release evidence](evidence/engineering.txt) includes every cost line, capacities, sensitivity results, motion and thermal residuals. [The reproducible example](../crates/steps-core/examples/evidence.rs) reads the four projects, checks the saved recommendation against a fresh search and repeats the ranking. The numbers below come from the same release profile on an Apple M3 Pro, macOS 27.3, Rust 1.100.1. Timing numbers are observations from this machine. Mechanical performance and prices are predictions.

| Default 6:1 examples | Planetary | Cycloidal |
| --- | ---: | ---: |
| Diameter × thickness, mm | 110.00 × 78.48 | 104.00 × 79.48 |
| Installed mass, kg | 1.610 | 1.537 |
| Continuous delivered at 180 rpm, N·m | 3.000 | 3.000 |
| Estimated continuous capacity at 180 rpm, N·m | 6.105 | 3.627 |
| Warm peak delivered at rest for 1 s, N·m | 9.000 | 9.000 |
| Efficiency at continuous request | 82.31% | 71.79% |
| Settled winding / case, °C | 54.2 / 49.0 | 78.5 / 72.0 |
| Estimated USD per build | 390–605 | 397–613 |
| Output turns per six input turns | +1 | −1 |
| Smallest sampled gap, mm | 0.05515 | 0.07937 |
| Simulated warmup, s | 11,013 | 12,486 |
| Elapsed solver time, ms | 7.79 | 6.18 |

**Numerical consistency.** Halving the thermal step from 0.10 to 0.05 s also halves pulse and motion steps. Both passes persisted. Settled winding values agreed to 0.001 °C. Endpoint speed was 180 rpm. Motion energy residual fell from about 0.060 J to about 0.030 J in both examples, below 0.1% of input energy. The tests enforce 0.5% for the combined balance and 10⁻⁵ J for standalone thermal and motion checks.

**Power and sensitivity.** Ten N·m at 300 rpm requires 314.159 W at the output. A 300 W supply prevented a steady pass with a separate diagnostic winding and custom driver, regardless of the additional size misses. With the reference windings a 12 V bus prevents both examples reaching loaded speed. Increasing convection from 11 to 21 W/(m²·K) changes cycloidal sustained capacity from 3.627 to 5.467 N·m. Changing ten turns to thirteen increases Kt from 0.1869 to 0.2429 N·m/A and resistance from 0.0617 to 0.0811 Ω.

**Auto-fix.** [Review a failed solve](evidence/graphite-auto-fix.png). The 30 N·m continuous, 300 rpm example uses the default 112 mm diameter and 88 mm thickness limits. With the default 48 V drive the model predicts an electrical ceiling of 355.4 W against 942.5 W required at the shaft. The tested alternative retains 30 N·m peak at the separate pulse conditions, with 6.32 N·m continuous at 300 rpm. This is a simulated example. It is not a hardware rating.

**Search and infeasibility.** The release runner evaluated 15,122 trials, including repeats and 1,211 preliminary passes. The starting design screened in under 1 ms. The first fully evaluated match took 50 ms and the complete ranking took 78 ms. The packaged UI showed 91 ms in a separate run. Automatic formulation adds a 450 ms pause after editing. A 50 mm limit with 39 mm stator radius locked yielded +51.60 mm in both families. In the separate [keyboard entry check](evidence/near-miss.png), a 50 mm specification with unlocked geometry yielded +40.40 and +46.00 mm. The editor preserved the current design. A miss is local to the sampled domain.

**Substitutions.** Selecting the [6806 open bearing](evidence/bearing.png) changed the journal from 25 to 30 mm, removed the 25 mm circlip, added about 5 g and increased estimated midpoint cost by $0.20. With a 20/34 tooth pair the stock sun limited sustained output to 1.626 N·m. Marking it unavailable produced the separate machined line and a 5.510 N·m screen. A 51 mm custom board fit with a partial bill. A 140 mm board failed the envelope check. Tightening assumed process capability from ±0.080 to ±0.010 mm reduced the custom case from four notes to two.

**Native workflow.** The released interface was exercised for search, 3D picking, isolation, bearing swap, family switching, undo and redo, time scrubbing, changing the envelope and stale-result handling. The first native Save As attempt stalled. Sampling showed a blocking main-thread dispatch. Switching to a main-thread asynchronous sheet fixed it. The saved [formulated.steps](../examples/formulated.steps) was created in the app and reopened through the Mac picker. Cancellation was exercised at the evaluator boundary. The very short jobs made manual interruption in mid-computation hard to reproduce. Continuous trackpad drag behavior needs a hands-on check.

**Original presentation and packaging.** Compare the [early deck](evidence/early-deck.png) with the final [920 × 660](evidence/narrow.png), [1100 × 740](evidence/mid.png) and [1360 × 852](evidence/workspace.png) views. The smaller view retains the four main tabs, replay, undo and redo. Improved retainer visibility exposes the cycloidal profile. The [orbit capture](evidence/orbit.png) recorded an 8.3 ms smoothed frame interval. This is a spot reading, with no percentile or minimum frame-rate guarantee. Metal logged a fallback for bindless egui textures. The controls and 3D scene rendered normally.

Formatting, Clippy with warnings denied and all four engineering tests passed. The ad hoc signature verified both before packaging and after extracting the ZIP to a temporary directory. The [extracted executable](evidence/archive.png) opened its bundled recommendation away from the repository using embedded assets. The native app needs no backend or external solver. Supplier links and the first source dependency download require connectivity.

## Remaining blockers and what to do next

These affect reliance on the design or public release. The local first pass is available for review.

| Priority | Blocker and impact | Next evidence or change |
| --- | --- | --- |
| 1 | Physical calibration. Leakage, steel loss, friction, load sharing, heat paths and temperature proxies can change rankings. The cycloidal example is particularly sensitive to cooling. | Measure winding resistance, no-load current, back EMF, output torque, input power and winding, rotor and case temperatures on matched hardware. Estimate uncertainty and compare against held-out measurements. |
| 2 | Fabrication readiness. Nominal gaps are near or below the ±0.08 mm shop assumption. Pin and bearing screens, single-disc balance, fastening, retention, PCB access, leads and insulation are preliminary. | Obtain actual vendor drawings, check datums, fits, retention, loads, eccentric balance and cable paths. Review complete tolerances and contact stresses before releasing machining drawings. |
| 3 | Cost confidence. The 19-record catalog mixes listed prices and allowances. There are no live stock checks, quantity quotes or verified marketplace offers. | Obtain quotes for the top alternatives, including lamination stacks and setups. Add validated low-cost alternate suppliers and expose delivered cost per quantity. |
| 4 | Public distribution. The Mac build is locally signed. Source and original-asset licenses remain undecided. The inventory flags missing crate notices. | Choose licenses, audit third-party notices and provenance, configure signing and notarization, then publish to the chosen remote. |
| 5 | Usability and scale. The desktop prototype has a scrolling inspector, group-level selection, a bounded sampler and a simple fixed-step solver. | Observe novice and expert sessions, stress rapid edits and long jobs, check trackpad and keyboard navigation, then profile high-turn geometry and add adaptive search where needed. |

After the review, prioritize measurement and fit work before adding machining exports, further reducer families, detailed controller behavior or robot-level design. No vendor preset, firmware, public API, service, batch UI or robot workspace is included.
