# First-pass goal prompt

Use this prompt from the repository root to describe the first pass. The [phase record](progress.md) and [handoff](handoff.md) describe the delivered state.

```text
/goal Implement the complete first pass of steps in this repository. Follow all ten phases in docs/plan.md and the engineering checks in docs/engineering.md. Maintain docs/progress.md throughout. Make routine choices independently using the editable defaults. Continue through packaging and verification without stopping for intermediate approval.

Build the native Rust and Bevy 0.20.1 workspace. The simulated actuator, scene, meshes, picking and motion are fully 3D in Bevy. Use $leng-design for UI and interaction only. Use Sculta Studio offline to author distinct purchased parts. Bundle the models and catalog.

Implement the five-input Spec Formulator, custom wound motors, single-stage planetary and cycloidal reducers, editable assemblies, cost estimates, manufacturing advisories and a local simulation. Continuous torque must hold at the specified loaded speed. Test peak separately from a warm start at zero speed for one second by default.

Prioritize engineering correctness, responsiveness, visual quality, maintainability and usability. Use calculated values throughout and distinguish estimates from measurements. Preserve locks, explain infeasible requests and prevent stale results. Keep the application local. Defer robots, firmware, machining export, external solvers, a backend and a batch interface.

Build, run, inspect and refine the real app. Verify both architectures, search replay, constrained misses, simulation convergence and energy, editing, save and reopen. Fix issues found and preserve reproducible evidence. Complete every phase with a runnable native build.

Deliver the codebase walkthrough, implementation decisions, measured results, remaining assumptions, blockers and prioritized improvements. Stop for owner review.
```

Originals are the [project plan](https://chatgpt.com/space/page_f822d8ad991081919b1985e6e59e023a) and [engineering guide](https://chatgpt.com/space/page_05999d72671c8191bcaae9d0c4937002). The local versions make this prompt usable offline.
