# Inputs, parts and rights

## Reading the bill

The [catalog](../assets/catalog/parts.json) contains 19 records. The snapshot is dated 2026-12-24. Each record has an identifier, supplier, variant, fit description, URL, price basis and optional model key. Purchased items are priced per piece, except wire by metre used. The application operates offline. A supplier link opens externally only on request.

| Basis | Interpretation |
| --- | --- |
| Listed | Observed USD listing stored in the snapshot. Check the variant, availability and quantity breaks before ordering. |
| Allow. | USD estimate with ±25% spread. A source link identifies a reference component. The estimate is independent of the supplier's live price. |
| Entered | User value for the saved project. Clear **Price known** to mark it unpriced. |
| Make | Machining, material, setup, labor or consumable allowance with ±35% spread. Setup is amortized over build quantity. |

The displayed unit range sums low and high estimates independently. It excludes taxes, shipping, minimum order waste, special tooling beyond setup, failed parts, test fixtures and engineering labor. An unknown price yields a partial bill and removes the total from cost comparisons. The date is the library snapshot date. User overrides remain project-local. No live inventory or AliExpress offer is represented. Marketplace sourcing still needs stable variant identifiers, verified quantities and landed prices.

## Hardware and electrical assumptions

- The [moteus-n1](https://mjbots.com/products/moteus-n1) and [moteus r4.11](https://mjbots.com/products/moteus-r4-11) include magnetic position sensing. The shaft uses the [diametric target](https://mjbots.com/products/diametric-disc-magnet). The board limit profiles use uncooled current figures, interpret the phase amplitudes as sinusoidal peaks and divide by √2 for RMS. The assumed one-second burst window, board losses of 2.5%, mount pattern, masses, connector margin and the r4.11 height require validation. A listed power figure at one bus voltage is used as a ceiling. The r4.11 is outside its range at the default 48 V. A user board is a rectangular keepout and limit profile with a centered encoder.
- The [10 × 10 × 2 mm](https://www.supermagnete.de/eng/data_sheet_Q-10-10-02-N.pdf) and [20 × 10 × 2 mm](https://www.supermagnete.de/eng/data_sheet_Q-20-10-02-N.pdf) magnets define the segmentation. The model takes the midpoint of the N45 remanence interval and uses 80 °C as a preliminary case-temperature cutoff. Rotor temperature and magnetic operating point need independent verification.
- The [KHK SSA table](https://khkgears.net/pdf/ssa.pdf) supplies the stock SSA1-20 reference. The editor selects it at 20 teeth, module 1 mm, 10 mm width and 0.08–0.18 mm requested backlash with the fixed 8 mm bore and 20° profile. Backlash compatibility is a design assumption. Check the manufacturer's conditions for tooth strength and surface durability. Exclude the stock sun to force a machined one.
- The catalog links individual Bearings Direct bearing variants, Accu dowels, spacers, circlip and screws and Remington Industries wire gauges. Bore, OD and width inform the design. Static load cutoffs, mounting details and allowable pin forces are engineering allowances. Supplier orderability, lubrication, exact seats and shaft retention need review.
- The [Bureau of Standards copper tables](https://nvlpubs.nist.gov/nistpubs/Legacy/circ/nbscircular31e3.pdf) support the winding resistivity convention. The [powercore non-oriented steel tables](https://www.thyssenkrupp-steel.com/en/products/electrical-steel/electrical-steel-non-grain-oriented/powercore-a/powercore-a.html) give context for grade-specific mass and loss measurements. The prototype's generic steel density, frequency fit, thermal paths and flux cap are assumptions. No specific cut stack has been characterized.

## Comparisons and exclusions

The [mjbots winding experiment](https://blog.mjbots.com/2020/07/29/testing-qdd100-stator-windings/) motivates comparing turns, current and speed together. [Stoch Lab](https://www.stochlab.com/projects/CodesignOptimization.html) and the [Roozing cycloidal prototype](https://ris.utwente.nl/ws/portalfiles/portal/295490006/3D_printable_low_reduction_cycloidal_gearing_for_robotics.pdf) informed scope and review questions. Their measurements do not calibrate these geometries. No exact presets were added for [Urs et al.](https://arxiv.org/pdf/2202.12395) or [qdd100](https://mjbots.com/products/qdd100-beta-3). The former uses a bought motor, and the latter's separate ratings cannot establish the requested loaded operating point and custom construction.

## Asset pipeline

[authoring/catalog.py](../authoring/catalog.py) authors 16 distinct stock models in Sculta Studio. [Editable sources, mesh reports and four-view renders](../authoring/parts) accompany the [packaged GLBs](../assets/models). Wire is fungible. The application constructs each fitted winding from the selected conductor. Custom motors, gears, discs, enclosures, carriers and boards are generated in Rust.

Each model uses a component-centered frame in mm. The GLB importer converts the exported Y-up convention into the assembly's +Z shaft frame and shares geometry among identical instances. Exceptionally, the M3 origin sits at the head bearing surface, the shank extending along −Z. Mounting patterns and electronic component placements are visual approximations. The supplied models were authored for this project. No vendor CAD or brand artwork was imported. Mesh validation verifies topology of the authored objects. It cannot certify a vendor fit or the absence of contacts in an assembled drive.

To reauthor the catalog, use an environment with Sculta Studio's Python package on `PYTHONPATH` and invoke `python3 authoring/catalog.py` from the repository root. This is a maintainer operation that regenerates source, previews and assets. Recheck every report and compare mounts and axes in the running app. The normal Cargo build uses the committed assets.

## Distribution preparation

- The UI uses locally converted and renamed Plex Sans and Plex Mono font files. The earlier studies also used Oxanium. See [font licenses](../assets/fonts) for the original copyright statements, SIL Open Font Licenses and fallback font notices. The [direction record](../.leng/direction.md) documents the Drawing board interface. Bevy renders the actual scene.
- [Third-party inventory](third-party.txt) covers the locked Apple Silicon Cargo graph including build dependencies. The Mac bundle contains a copy. The web packaging script generates a separate `third-party.txt` from the locked `wasm32-unknown-unknown` graph alongside the site. Each inventory groups the notices present in the crate archives. Some packages omit top-level notices. Resolve the entries marked with a dash and review bundled data and fonts before a public release.
- The owner has yet to select licenses for the new source and original assets. No external publication or commercial distribution was performed.
