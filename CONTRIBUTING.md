# Contributing to steps

Start with the [README](README.md) and [engineering conventions](docs/model.md). Use the locked Rust workspace. Keep calculations in `steps-core` and GPU or window concerns in `steps`. A change to tessellation must leave engineering quantities unchanged.

## Making a change

- Add units and provenance to physical assumptions. Use millimetres for shop dimensions, rpm for project speeds, radians for poses and SI in the equations. Keep physical calculations in `f64`.
- For a new reducer, extend `Family` and `Reducer` with geometry, capacity checks, motion, losses and clearances. Add the relevant design parameters, search domain, BOM and scene builder. Check both signs of the output ratio with a full cycle.
- For a catalog item, add a stable ID and supplier variant, record the price basis and observation date, check fits against the model, and keep the generated GLB and editable source together. See [provenance](docs/sources.md). Avoid third-party meshes without redistribution rights.
- Treat existing project files as user data. Bump the model or schema for incompatible changes, add an explicit migration when available, and keep the original file intact on failure.
- Run the verification commands in the README. Check the affected workflow in the application, capture the view with F8 and update the evidence with the hardware, build profile and settings used. Keep numerical checks tied to tracked simulation quantities.
- For dependency changes, refresh Cargo.lock and review the Mac notice inventory. `python3 authoring/notices.py` refreshes the inventory from cached crates. Python is optional for contributors maintaining release metadata or Sculta assets.

Describe the observed behavior, changes in the engineering assumptions, reproduction steps and any limits on validation. The project owner still needs to select the source and original asset licenses before public distribution.
