# steps — Engineering guide and acceptance checks

Use this guide with the [implementation plan](plan.md). It defines how the first pass should behave and what to demonstrate in the running app. The numerical defaults are editable starting points for the prototype.

# One design drives the entire workspace

A customer enters a specification. The Formulator searches locally, proposes a design and opens it in 3D. When the customer changes the winding or a bearing, the affected geometry, bill of materials and performance estimates update together. **Run Simulation** evaluates that exact revision.

| Owner | Responsibility | Output |
| --- | --- | --- |
| `crates/steps-core` | Typed dimensions, parts, design rules, geometry, performance, search and simulation | A versioned design, evaluated assembly, warnings and traces |
| `crates/steps` | Bevy window, interaction, background jobs, files, charts and rendering | A native workspace showing the current design |
| `assets/catalog` | Sourced records, pricing, tolerances and mounting data | Compatible purchased parts and their cost ranges |
| `assets/models` | Reviewed Sculta assets, origins, materials and level of detail | Reusable visual models of distinct purchased parts |
| `docs` and `examples` | Operating assumptions, data sources, sample projects and recorded checks | An independent way to reproduce the handoff |

Keep the engineering model in Rust with double precision and SI units. Convert millimeters, rpm and degrees at the edges. Give each component a stable ID, local coordinate system, mounting features, source and revision. Derive render meshes at the last step. Rendering detail must never change mass, fit or performance.

Use one internal reducer interface for allowable ratios, part generation, mounting, kinematics, loss estimates, load checks and cost. Keep board dimensions and electrical limits separate from future firmware behavior. Add another reducer through this interface without branching throughout the editor.

Save a versioned local project with requirements, assumptions, selected design, locks, referenced catalog records and model versions. Save atomically. A missing part or newer schema must leave the original file intact. Reopen a saved design without silently substituting a supplier or reoptimizing.

Give every edit a revision. Run search and simulation on immutable snapshots using [Bevy’s background task pool](https://docs.rs/bevy_tasks/0.20.1/bevy_tasks/). Cancel superseded work, reject late results and mark old plots stale. Let users keep working while calculations run.

# What users see

| Moment | Main view | User action |
| --- | --- | --- |
| New project | Five fields with units, a small assumptions summary and an example | Enter a spec or open a local design. |
| Searching | Progress and a provisional design when one is available | Edit targets or cancel without losing the previous selection. |
| Recommended design | The actuator, actual versus required values, mass, cost range and tradeoffs | Compare a runner-up or inspect a component. |
| Editing | Assembly tree, large 3D viewport and inspector linked by selection | Adjust a dimension, swap a part, lock a choice, undo or redo. |
| Simulating | Time plots, active limit and synchronized motion | Cancel, scrub a trace or inspect the component that limited performance. |
| No qualifying design | Closest evaluated alternatives with numerical shortfalls | Relax a target or unlock a part explicitly. |

Use a neutral studio background, readable engineering type, realistic metal, magnet, copper and PCB finishes, and consistent selection outlines. Orbit, pan, zoom, frame, isolate, hide and explode must work with mouse and trackpad. A section view or removable housing must reveal the windings, supports and reducer motion.

Keep units visible, support keyboard entry and tab order, and pair color with text. Explain unfamiliar values next to the control. Advanced inputs should remain reachable from the same design. Editing a part must never silently replace it with another candidate.

# Engineering calculations

## Motor and electrical supply

Start with a three-phase radial flux permanent magnet outrunner. Generate compatible slot and pole combinations, a laminated stator stack, rotor bell and back iron, purchased magnet segments, air gap, insulation, end turns and balanced winding layouts. Include wire diameter, parallel strands, turns, winding direction and termination. Keep the motor custom for every candidate.

Derive the winding factor, usable copper area, conductor length, phase resistance, temperature dependence, magnetic flux estimate, torque constant and back EMF in one documented convention. Distinguish phase RMS and peak current, line and phase voltage, and DC bus limits. Account for winding fit, saturation, voltage headroom, copper and iron losses, friction and rotor inertia.

Use sourced material properties and explicit estimates for leakage, saturation and heat paths. State the range where the approximation is useful. Show sensitivity to uncertain parameters near a limit. The [mjbots winding comparison](https://blog.mjbots.com/2020/07/29/testing-qdd100-stator-windings/) gives a practical check on changes in current and voltage requirements.

## Transmission and packaging

| Family | Generate | Check |
| --- | --- | --- |
| Single-stage planetary | Fixed internal ring, sun input, planets, carrier output, pins, supports and involute teeth | Common module and pressure angle, tooth relationship, planet spacing and phasing, interference, width and load sharing |
| Cycloidal | Eccentric input, bearing, pin ring, offset disc profile, output pins and carrier | Profile cusps and self-intersection, pin clearances, eccentric travel, output hole travel, disc thickness and imbalance |
| Both | Shafts, shoulders, fastener patterns, bearings, encoder target, end caps and housing | Load path, fits, axial stack, radial clearance, bearing loads, retention, access and cable space |

Use explicit kinematics for motion. For the standard fixed-ring planetary, an 18-tooth sun, 36-tooth planets and a 90-tooth ring give a 6:1 ratio. Three equally spaced planets satisfy the simple assembly phasing check. For the fixed seven-pin ring with a six-lobe disc, six eccentric turns give one output turn in the opposite direction. These examples check ratios and direction only.

Build internal and external tooth profiles, disc curves, holes and recesses from design dimensions. Sample a full repeating motion cycle and refine close clearances. Distinguish intended contact from interference. Warn about doubtful tolerance stacks and manufacturing difficulty. Keep impossible geometries editable, explain the specific conflict and exclude them from qualified recommendations.

Use [Stoch Lab’s actuator designs](https://www.stochlab.com/projects/CodesignOptimization.html) and [Roozing and Roozing’s cycloidal prototype](https://ris.utwente.nl/ws/portalfiles/portal/295490006/3D_printable_low_reduction_cycloidal_gearing_for_robotics.pdf) as engineering references. Check the assumptions for each layout before applying measured losses to a different geometry.

## Parts, prices and manufacturing

Seed enough purchasable sizes to build both families and demonstrate a real substitution. Cover bearings, dowels and rollers, standard gears, fasteners, spacers, retaining hardware, magnets, wire, encoders and controller boards. Record supplier, exact variant, source link, dimensions, fit, material, quantity basis, currency, date, stock evidence and confidence where known. Include low-cost suppliers such as AliExpress when a listing identifies the exact variant.

Maintain a separate record for a standard gear and its machined equivalent. Require compatible tooth geometry, bore, hub, width and material. When no suitable purchased option exists, generate the machined part, process, dimensions and price estimate. Keep the sourcing decision visible.

Allow the user to define a custom controller board by outline, mounting holes, connector clearance, bus voltage, current limits, duration ratings and estimated losses. Fit the selected board or account for its external placement. Attribute every limit to a documented value or a visible assumption.

Use Sculta Studio during asset creation. Calibrate in millimeters, check axes and mount locations, run strict mesh validation and review at least two views per distinct model. Bundle the GLB output and keep editable sources and attribution available. Instance repeated hardware. Generate custom motor and gearbox meshes in Rust. The build and the app must run without Sculta, Python or external solvers.

Separate purchased, custom and consumable costs. Include stator lamination processing, winding labor, stock, setup, machining, finishing and assembly. Show the cost basis per unit, quantity, ranges and exclusions. Leave unknown costs visible. An unpriced item must never make a design appear free or win a cost comparison.

Attach each manufacturing warning to a part and feature. Show the relevant clearance or tolerance, assumed process capability and a practical alternative. Cover hobby tooling and outsourced processes. A warning can coexist with an otherwise feasible design.

# Simulation and selection

## Run Simulation

Use one Rust evaluator for search and verification. The fast path estimates operating limits. The detailed run follows the selected actuator over time and records what it can actually deliver. Keep the integration step independent of rendering and allow cancellation.

1. **Continuous operation.** At the requested output speed, compute the current and supply voltage needed for the requested load. Couple winding, stator, housing and ambient temperatures through thermal resistances and heat capacities. Update losses as the motor heats. Check sustained ratings and a stable thermal equilibrium. Report nonconvergence explicitly.

2. **Peak operation.** Start from the settled thermal state by default and evaluate a low-speed pulse with peak electrical and mechanical limits. A failed continuous run cannot establish a warm peak pass. At standstill, report torque, current and holding losses. Mark efficiency as inapplicable.

3. **Motion and limits.** Use a defined load and reflected inertia for a ramp or load step. Record actual speed and torque under saturation, along with current, input and output power, efficiency, losses and temperatures. Label imposed speed in operating point tests separately from predicted motion. Show when and why a target was missed.

4. **Review.** Plot requested and achieved values with units, linked cursors and the first active constraint. Preserve the exact design revision and assumptions. If the detailed run overturns the screening result, withdraw the pass, explain the difference and evaluate the next eligible candidate.

Check that input energy matches mechanical work, stored energy and losses within a documented numerical tolerance. Check that reducing the integration step leaves the reported limits stable. These checks establish numerical consistency. Only measurements on matching hardware can establish prediction accuracy.

## Spec Formulator

Search both reducer families with the same requirements. Enumerate discrete hardware, tooth or pin counts, slot and pole choices and winding options. Bound continuous dimensions by packaging and fit. Reject incompatible combinations cheaply, then refine around competitive candidates. Cache reusable calculations and build detailed meshes only for designs shown.

Apply user locks before ranking. A match must meet the two torque tests, requested speed, diameter and thickness. Separate qualified predictions, near misses and candidates with missing critical data. State the search range and distinguish an exhausted search budget from proven impossibility.

Compare feasible candidates on continuous output torque capacity per installed kilogram and electrical-to-output efficiency at the requested operating point. Show volumetric density, mass and estimated unit cost beside them. Eliminate candidates worse on every comparable objective. For the first pass, weight normalized torque density and efficiency equally and use lower estimated cost to break close scores. Keep ties deterministic and the rule visible.

Present the best design found and meaningful alternatives such as a lower-cost build or a more efficient winding. Explain the difference in physical units. Never silently raise the allowed size, lower requested torque or invent a substitute part. Show a precise shortfall when none qualifies.

# Evidence for the final review

Use real interactions, recorded simulation values and release builds. Keep verification focused on the shipped workflow. Recheck earlier phases after integration.

| Case | Evidence to preserve |
| --- | --- |
| Beginner workflow | From a clean launch, complete the five fields, inspect an editable design, run it, save it and reopen it. |
| Architecture coverage | One complete, calculated example per family with part quantities, dimensions, realistic visuals and a motion check. |
| Independent power check | For 10 N·m at 300 rpm, evaluate 10 × 2π × 300 / 60 ≈ 314.16 W at the shaft. A power cap below this must prevent a steady pass. |
| Infeasible request | Shrink the envelope below a locked part. Show a dimensional shortfall, retain the edit and recover by unlocking or resizing. |
| Catalog and manufacturing | Substitute a bearing, remove a matching gear, change a tolerance and fit a custom board. Confirm geometry, cost and warnings update. |
| Engineering sensitivity | Change winding turns, bus voltage and cooling separately. Record which limit changes, compare energy totals and repeat at half the time step. |
| State integrity | Edit during search and simulation, undo and redo, cancel, reopen and check for stale results or lost selections. |
| Presentation | Inspect both assemblies, exploded and internal views, material scale, plots, keyboard focus and window resizing on the actual native build. |
| Performance | Record machine, build profile, search bounds, candidate count, time to first recommendation, final ranking time, simulation time and orbit frame times. |

Use at least one feasible example per family and one deliberately infeasible request. The 10 N·m example checks arithmetic and reporting, with no assumption that a physical design fits those dimensions. Identify measured, vendor-specified and estimated properties in the review.
