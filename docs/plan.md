# steps — QDD actuator implementation plan

A customer enters five requirements and gets a custom quasi-direct drive (QDD) actuator they can inspect, modify and simulate. The first pass is complete when a beginner can follow that path in a native app and an expert can trace the result back to individual components, assumptions and calculations.

# What the first pass delivers

- **Spec Formulator.** Ask for peak torque, continuous torque, output speed, maximum diameter and maximum thickness. Search automatically for designs that meet the targets, favor high efficiency and torque density, and keep cost in view.

- **Torque at speed.** Match continuous torque at the requested output speed once the actuator reaches a steady temperature. Evaluate peak torque separately at low speed by default. Let experts change the peak speed.

- **Parametric design.** Let users configure one actuator and edit its parts in 3D. Include single-stage planetary and cycloidal reducers in the first release. Leave room for other transmissions.

- **Custom motor.** Design the stator, rotor and windings together with the reducer. Treat these as custom parts, including machining and winding. Exclude complete motors, kits, stators and rotors from the purchased parts catalog.

- **Parts catalog.** Cover affordable standard parts, including bearings, fasteners, gears, magnets, encoders and controllers. Support custom controller boards and a machined option for unavailable gears. Use Sculta to create realistic 3D models for distinct parts.

- **Manufacturing guidance.** Account for outsourced machining and hobbyist equipment. Warn about tight tolerances and other manufacturing limits while letting users continue.

- **Run Simulation.** Evaluate the current actuator locally with a single button. Track predicted performance against the customer’s requirements and allow future controller models.

- **Native application.** Use pure Rust and Bevy 0.20.1. Plan for an open-source GitHub release and possible commercial use.

# How a design qualifies

Suppose a customer enters 10 N·m continuous, 30 N·m peak, 300 rpm, 100 mm diameter and 45 mm thickness. These are example inputs.

| Check | What the design must achieve |
| --- | --- |
| Continuous | Sustain 10 N·m at 300 rpm, about 314 W at the output shaft, within thermal limits. |
| Peak | Deliver 30 N·m in a separate low-speed test. The first pass uses a one-second pulse at standstill from the warm state. |
| Size | Fit within 100 mm diameter and 45 mm thickness. |

Reaching 300 rpm without a load and reaching 10 N·m at rest would leave the continuous requirement unproven.

# Working defaults for the first pass

These implementation choices keep the main form at five fields. Expose the operating assumptions under **Advanced** and save them with each project.

| Decision | Starting point |
| --- | --- |
| Peak test | One second at zero output speed after continuous operation reaches a steady temperature. Allow speed, duration and starting temperature to change. |
| Electrical supply | 48 V nominal. Apply the selected board’s voltage, current and duration limits and any lower supply limits. Flag missing ratings. |
| Thermal conditions | 25 °C ambient, still air and no extra heat sink. Allow cooling and mounting assumptions to change. |
| Size and mass | Include housing, end turns, bearings, internal electronics, rigid connectors and fixed protrusions. List external boards and flexible leads separately. Include all required parts in cost. |
| Economics | Estimate a one-off build in USD with dated part prices and fabrication ranges. Show what the total excludes. |
| Ranking | Require all five targets. Balance sustained torque per kilogram and efficiency at the requested operating point. Prefer lower cost among close results. |

Report the best design found in the explored range. Show uncertain inputs and separate predictions from physical measurements. Manufacturing warnings remain advisory. An assembly that cannot fit or deliver the required output must never receive a passing result.

# Implementation phases

Build in order and continue through all ten phases. Keep a short record in `docs/progress.md` of what works, how it was checked and which choices changed. Use the engineering guide for component rules, calculations, and the checks to repeat before handoff.

[Engineering guide and acceptance checks](engineering.md)

## 1 · Initialize the repository

Use the existing Git repository. Set up a Cargo workspace with `steps-core` for engineering and `steps` for the native app. Pin Bevy to `=0.20.1`. Add a lockfile, ignore rules, asset directories, examples and a README. Document architecture, equations, data sources, asset rights and how to contribute.

**Check.** A clean checkout builds and opens a Bevy window with `cargo run -p steps`. The README identifies the tested toolchain and explains how to start the project.

## 2 · Connect the five inputs to a saved design

Build the form, unit handling, advanced assumptions, local project format and edit history. Give requirements, assembly parts and simulation results stable identities. Add a basic 3D viewport and linked inspector. Make changes reversible from the first editable design.

**Check.** Enter the example, confirm the shaft power calculation, change a dimension, undo it and reopen the saved project. Invalid entries explain what to correct without erasing valid work.

## 3 · Build the parts library and cost model

Create a versioned local catalog for the hardware, electronics and materials needed by both assemblies. Connect fit, mounting, price and sourcing records to Sculta models. Support user-defined driver boards. Separate purchased items from winding, fabrication and assembly costs.

**Check.** Swap a component and watch its model, dimensions, quantity and cost change together. Confirm that an unknown price stays visible and that the native app can load the bundled models offline.

## 4 · Generate the custom motor

Model a three-phase radial flux outrunner with editable stator laminations, rotor, magnets, air gap and winding geometry. Derive motor constants, losses, mass and limits from the chosen geometry and materials. Generate the motor meshes in Rust.

**Check.** Change turns and conductor size. Check winding fit, resistance, available speed and heating. The cutaway, winding schedule and predicted performance must refer to the same motor.

## 5 · Complete the planetary actuator

Add the sun, planets, fixed ring, carrier, bearings, shafts, housing, encoder and controller. Connect available gears to the catalog and generate a machined equivalent when needed. Calculate ratio, loads, losses, clearances and the complete assembly size.

**Check.** Open an editable actuator, rotate the input through six turns on the 6:1 example and verify one output turn. Change the ratio and inspect the updated assembly, part list and cost.

## 6 · Complete the cycloidal actuator

Add the eccentric, pin ring, profiled discs, bearings, output pins and carrier through the same reducer interface. Use the same motor, housing, catalog and assessment rules. Show eccentric motion and identify part conflicts at relevant rotation angles.

**Check.** Inspect a complete motion cycle for a six-lobe, seven-pin example. Verify direction, ratio and clearances. Switch families without losing the five original requirements or silently dropping incompatible locks.

## 7 · Run a realistic single-actuator simulation

Connect **Run Simulation** to the selected revision. Model electrical limits, transmission losses, inertia and temperature over time. Measure predicted continuous operation, a short peak event and response to a load change. Present requested versus achieved values and the first limiting condition.

**Check.** Run both families. Lower the supply limit and change cooling independently. Confirm that results change for physical reasons. Check power balance, numerical stability and stale-result handling.

## 8 · Automate the Spec Formulator

Search both families in the background. Filter for fit and operating limits, refine competitive candidates and verify the leading designs with the simulation model. Rank them by torque density and efficiency, account for cost and explain the tradeoff. Keep expert locks intact.

**Check.** Demonstrate a match for each family, compare alternatives and force a miss. Report the exact shortfall. Repeating an identical search under the same settings must reproduce the final ranking.

## 9 · Finish the 3D workspace

Refine the guided path and expert inspector. Add linked selection, orbit, pan, zoom, isolate, explode and internal views. Connect the cost breakdown, supply links, manufacturing warnings and simulation traces to the affected parts. Polish lighting, materials, keyboard entry and resizing.

**Check.** Complete the workflow without leaving the app. Inspect the internal motion of both reducers, swap a part, rerun, save and reopen. Check that controls stay usable during computation and that units and warnings remain legible.

## 10 · Verify, package and hand off

Build and launch a release version with its catalog and assets. Run the engineering guide’s scenarios, fix defects and repeat affected checks. Prepare the source tree and attribution for open-source distribution. Save sample projects, screenshots, measurements and reproducible launch instructions.

**Check.** Hand over the native build and walkthrough below. Confirm that the examples use live calculations, the application works offline and the evidence matches the delivered revision.

**Reference designs.** Include a preset only when the motor and gearbox can be modeled faithfully and the files can be redistributed. The [Urs et al. actuators](https://arxiv.org/pdf/2202.12395) use a purchased RI50 motor. The [qdd100 specifications](https://mjbots.com/products/qdd100-beta-3) report torque at rest and separate speed figures. Neither currently supplies a verified custom motor preset. Their measurements can inform individual checks under matching conditions.

# What the owner receives

- A runnable native build, source, setup instructions and editable example projects for both transmissions.

- A walkthrough from the five inputs to the recommended assembly and simulation results, with the code locations responsible for each step.

- The implementation choices and assumptions, including model limits, price sources, asset provenance and anything that needs engineering review.

- Results from the actual build, including accuracy checks, search time, simulation time and responsiveness. Record what was measured and what remains an estimate.

- After the full first pass, a list of any remaining blockers with impact, evidence and proposed fixes, followed by prioritized improvements. Pause for the owner’s review.

# Implementation boundaries

Use the current Apple Silicon Mac as the first verified target. Keep the app and calculations in Rust. Sculta is an asset authoring tool. Package its outputs so the app has no Sculta or Python dependency.

Leave machining exports, detailed controller firmware, driver board development, additional transmissions and robot design for later. Exclude general CAD, external solvers, a backend, a public API, a separate optimization service and a batch interface. Keep automated checks focused on tracked simulation quantities. Verify the user workflow directly.
