# Engineering model and assumptions

Model `radial-1.0` screens one radial-flux outrunner and one reduction stage. It is most useful for comparing nearby, positive-speed motoring designs with similar construction, cooling and lubrication. The reference case is a short, low-ratio actuator running at hundreds of output rpm. The editor permits wider exploration. No physical accuracy interval has been established.

## Conventions

The saved dimensions and analytic profiles use mm, speed uses rpm, torque uses N·m, temperature uses °C and cost uses USD. `MM = 0.001` and `RPM = 2π/60` convert lengths and angular speed where SI is needed. All engineering calculations use `f64`. Bevy receives vertex positions in metres and poses in radians with the shaft on +Z, looking from the output at the front view. The simulation plots positive output magnitudes. The 3D transforms preserve the signed direction.

## Motor

[drive.rs](../crates/steps-core/src/drive.rs) assigns the tooth at index i to the nearest of six signed phase sectors at electrical angle π·poles·i/slots. An integer tie rule keeps diametrically related teeth consistent. The minimum per-phase normalized phasor sum times the short-pitch factor gives the winding factor. Three equal coil counts, even poles and a factor of at least 0.7 are required. The tooth schedule is visible in the motor inspector.

The stack is 10, 20, 30 or 40 mm. Each pole uses 10 mm wide, 2 mm thick flat N45 pieces tiled axially. The rotor diameter admits the outer magnet corners plus 2.25 mm back iron. The motor and winding shapes, wire length, conductors and rotor mass follow the same design. The rectangular loop placement reserves enamel, liner and space between neighboring coils. A separate area check limits copper to 56% of gross slot area. Impossible coils draw only the routable portion and fail the fit screen. End connections and lead dress still require manual layout.

| Quantity | Calculation and interpretation |
| --- | --- |
| Bare wire | AWG diameter in mm equals 0.127 × 92^((36 − AWG)/39). Parallel strands share current. |
| Phase path | Estimated turn length times turns times slots/3, plus a 90 mm termination allowance. The BOM charges the total length across strands and phases. |
| Resistance | ρ·length/area at 20 °C, ρ = 1.724 × 10⁻⁸ Ω·m. Multiply by 1 + 0.00393·(T − 20). |
| Effective gap | 1.14 × (physical gap + 25/(6·stator radius)), in mm. The extra term approximates the flat magnet face. |
| Gap field | 1.345 T × 2/(2 + 1.06·effective gap) × 0.83. The leakage and slotting factors are assumptions. |
| Flux linkage | Estimated field times covered area, limited by a 1.65 T tooth cap and 0.95 stacking fraction, times turns, coils per phase and winding factor. |
| Torque constant | Kt = 1.5√2 × pole pairs × peak phase linkage, per equivalent RMS line ampere. Flux varies by −0.11%/K with case temperature as a magnet proxy. |
| Connection | The delta equivalent has 1/√3 of the star linkage and one third of the branch resistance. Inductance is estimated from magnetic path geometry with 8 µH stray allowance. |
| Core loss | Stator kg × (min(tooth field, 1.65)/1.5)² × (1.30 f + 0.38 f²), where f is electrical frequency divided by 50 Hz. These coefficients need measured steel loss data. |

See [material sources](sources.md) for the evidence behind inputs. The flux model does not resolve slot harmonics, saliency, cogging, armature reaction, localized saturation or demagnetization.

## Mechanical assembly

[reducer.rs](../crates/steps-core/src/reducer.rs) defines the common reducer representation. [assembly.rs](../crates/steps-core/src/assembly.rs) combines the rotor and stage envelopes, board placement, journals, core supports, end turns, fastener lands, carrier, end cover and output flange. Rigid outer dimensions include the end lands. The inner diameter is the larger of reducer OD and rotor OD plus 2.4 mm. Housing OD adds twice the editable wall and two 3 mm radial lands. Internal electronics add a rear envelope. External placement removes board and spacer allowances from installed mass and depth and preserves their applicable costs. The sensor target stays on the shaft.

Mass combines approximate volumes, material densities and lumped hardware allowances. Principal assumptions in kg/m³ are 8,960 for copper, 7,650 for electrical steel, 7,850 for steel, 7,550 for the magnets and 2,700 for aluminum. Rotor and reducer input inertia are reflected by the square of the reduction ratio. Carrier and user load inertia are added on the output side. The cylinder volume is πD²L/4, converted to litres for the capacity display.

**Planetary.** A sun with S teeth and planets with P teeth share a 20° involute and module. The fixed ring has R = S + 2P teeth. The positive reduction is G = 1 + R/S. The carrier rotates at input/G. Planet spin follows the relative sun and carrier speeds. The phase condition requires (R + S) to be divisible by the planet count. Checks cover adjacent tips, minimum roots, face width, backlash and phasing. The Lewis bending screen uses an assumed 115 MPa and a 1.5 load factor. The stock sun also gets a 0.33 N·m continuous input surface screen. A three-planet example uses 94.8% load efficiency and 0.063 N·m output drag in motion.

**Cycloidal.** A disc with L lobes inside L + 1 fixed pins orbits with radius e and rotates by −input/L. In its local plane the roller path is the difference of two circular motions, R exp(it) − e exp(i(L+1)t). The profile follows that curve offset inward by the 2 mm roller radius plus relief along its normal. Six output holes permit the carrier pins to travel through the eccentric orbit. Checks cover fold and curvature bounds, webs, eccentric shaft wall, pin load and axial fits. A six-lobe example uses 86.2% load efficiency and 0.188 N·m drag. Single-disc imbalance needs review.

[clearance.rs](../crates/steps-core/src/clearance.rs) checks the repeating mesh phase at 96 intervals and refines around the smallest gap twice. Planetary symmetry reduces the check to one relative tooth pitch after phasing. It measures sampled planet vertices against a folded sun or ring tooth. The cycloid check follows a roller over one full output turn against 512 profile segments and checks the output bore orbit. Penetration beyond 0.001 mm fails the detailed evaluation. The winding, shaft, fastener and bearing checks are dimensional screens. These methods leave skew, flank deflection, root fillets, tolerance accumulation, full 3D collision and bearing life for further analysis.

## Electrical and thermal calculation

[sim.rs](../crates/steps-core/src/sim.rs) evaluates an imposed speed and requested output load. For output speed ω, motor speed is Gω. The current request includes transmission loss, output drag and iron-loss torque. It is limited by reducer capacity, driver rating and duration, user line current, supply power and voltage.

- Phase RMS back EMF is Kt·Gω/3. The voltage test is (EMF + IR)² + (I·L·electrical speed)² ≤ (0.95·Vbus/√6)².
- The DC power calculation is (3I²R + I·Kt·Gω)/(1 − driver loss fraction). The smaller of board and supply power limits applies. Losses split into copper, iron, transmission and driver dissipation. An external driver still draws power but deposits its loss outside the case.
- Three thermal nodes represent winding, iron and case. Each follows C·dT/dt = generated heat + incoming conduction − outgoing conduction. Winding to iron resistance is 0.48 × 20/stack length K/W and iron to case is 0.68 × 40/stator radius K/W, using mm. Case conductance equals convection times cylindrical surface area plus the mounting term. Capacities use estimated component masses and specific heats.
- The continuous screen iterates the equilibrium heat balance up to 45 times with 0.001 K tolerance. A 16-step bisection gives sustained capacity at the requested speed. The transient run starts at ambient and seeks a temperature residual below 0.015 K within 18,000 simulated seconds. It stops on a limit. A failed steady state leaves the default warm pulse unproven.
- The peak test starts warm or at a user temperature. Holding efficiency is undefined at zero speed. The simulated current and heat remain visible. Default thermal, pulse and motion steps are 0.1 s, 0.005 s and 0.001 s respectively with bounds for thermal stability.
- The independent two-second motion test starts cold. A speed-following torque request with a 40 ms time scale acts on reflected inertia. Load changes from 15% to 100% at 0.8 s. The rated steady and pulse tests define qualification. The motion trace is diagnostic. It excludes regeneration, PWM, switching transients, field weakening, closed-loop firmware and elastic contact.
- Power balance uses integrated electrical input, shaft-load work, internal and external heat and kinetic energy. First-order electrical sampling and midpoint mechanical work give a finite residual. The examples require less than 0.5% of input, plus standalone thermal and mechanical residuals below 10⁻⁵ J. The half-step checks compare endpoint temperatures, speed, torque and pass status. Numerical consistency alone cannot validate physical accuracy.

## Search

[search.rs](../crates/steps-core/src/search.rs) starts from the current project. It uses a fixed sequence of 7,200 trials per unlocked family, or 32 with the motor, winding and reducer locked. The discrete domain includes six slot/pole pairs, 10–40 mm stacks, 0.40/0.55/0.70 mm gaps, 4–22 turns, 1–5 strands, AWG 20/22/24, star or delta, eight planetary tooth pairs or 5–10 cycloidal lobes. Search refines turns and radius around up to 14 leaders and a near miss. Locks constrain the space. Board placement is preserved.

**Auto-fix and automatic target edits.** When the first pass has no verified match, a second pass samples up to 14,400 trials per available family before local refinement. It explores radii up to 80 mm within an estimated fit, 1–32 turns, 1–7 strands, more modules and face widths, and 4–16 cycloidal lobes. Both passes preserve locks, board placement, custom controller profiles and operating conditions. A passing result must clear the detailed simulation. Compare alone still uses the original search without applying a choice.

If both passes fail, the solver considers a larger envelope first, ranked by the sum of relative increases in diameter and thickness. It checks up to 48 such candidates. Within the original envelope it can instead propose lower continuous torque at the same speed, trying to retain the peak requirement first. A separate simulation must pass at the proposed targets. The user must explicitly accept the revised targets. The drive power upper bound uses the largest compatible controller result from the lesser of the supply power after controller losses and three times the phase voltage ceiling times the continuous RMS current limit. It excludes motor and reducer losses.

Feasible designs earn 0.5 × (d/(d + 4) + η), with d the sustainable N·m/kg at requested speed and η loaded efficiency as a fraction. The scale 4 N·m/kg is a ranking choice. Rounded 0.005-wide score bands favor lower known midpoint cost. Unknown totals cannot win the cost tie. Each family keeps a separate frontier to preserve architecture choice. The detailed solver checks the leading, economical and efficient alternatives and considers replacements for failures. The search is bounded, includes repeated trials and provides no global optimum or proof of impossibility. The miss score combines counts of physical conflicts with relative dimensional and torque shortfalls. The individual shortfalls are shown in physical units.
