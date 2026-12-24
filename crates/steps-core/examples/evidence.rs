//! Reproduce engineering checks against the four bundled project fixtures.
use std::path::Path;
use std::sync::atomic::AtomicBool;
use steps_core::*;
fn verdict(e: &Evaluation) -> String {
    if e.passes() {
        "in range".into()
    } else {
        e.reasons()
    }
}
fn main() {
    let stop = AtomicBool::new(false);
    for family in [Family::Planetary, Family::Cycloidal] {
        let mut p = Project::default();
        p.design.family = family;
        let path = if family == Family::Planetary {
            "examples/planetary.steps"
        } else {
            "examples/cycloidal.steps"
        };

        let restored = Project::load(Path::new(path)).unwrap();
        assert_eq!(p, restored);
        let d = &p.design;
        let a = Assembly::new(d, &p.conditions);
        let m = Model::new(&a, d, &p.conditions);
        let cost = a.cost(d, &p.conditions, &p.catalog);
        println!(
            "{}  Ø{:.2} × {:.2} mm · {:.3} kg · {:.2}–{:.2} USD",
            family.name(),
            a.diameter,
            a.depth,
            a.mass,
            cost.low,
            cost.high
        );
        let turns = a.gear.output(6. * std::f64::consts::TAU) / std::f64::consts::TAU;
        println!("  Six input turns → {turns:+.3} output turns");
        for gap in a.gear.cycle(d) {
            println!(
                "  {} · {:.5} mm at {:.2}°",
                gap.feature, gap.gap, gap.input_deg
            );
        }
        for line in &cost.lines {
            println!(
                "    {:.2} × {} · {} USD/unit · {}",
                line.qty,
                line.label,
                line.unit
                    .map(|v| format!("{v:.2}"))
                    .unwrap_or_else(|| "unpriced".into()),
                line.basis
            );
        }
        for step in [0.1, 0.05] {
            let clock = std::time::Instant::now();
            let run = m.run(p.spec, step, &stop).unwrap();
            let elapsed = clock.elapsed().as_secs_f64() * 1e3;
            println!(
                "  dt {} s · settled {:.1} s · T winding {:.3} °C · cont {:.3} N·m · limit {:.3} N·m · efficiency {:.3}% · peak {:.3} N·m · motion {:.3} rpm · thermal residual {:.3e} J · mechanical residual {:.3e} J · {}",
                run.dt,
                run.equilibrium_seconds,
                run.evaluation.continuous.temperature.winding,
                run.evaluation.continuous.torque,
                run.evaluation.capacity,
                run.evaluation.efficiency * 100.,
                run.evaluation.peak.torque,
                run.trace.last().unwrap().p.rpm,
                run.residual,
                run.motion_energy_error,
                verdict(&run.evaluation)
            );
            let en = run.energy;
            println!(
                "  {:.2} ms · motion input {:.5} J · load {:.5} J · heat {:.5} J · stored {:.5} J · residual {:.5} J",
                elapsed,
                en.input,
                en.load,
                en.heat,
                en.kinetic,
                en.residual()
            );
            assert!(run.evaluation.passes());
            assert!(run.residual < 1e-5);
            assert!(run.motion_energy_error < 1e-5);
        }
        for (which, voltage, cooling, turns) in [
            ("baseline", 48., 11., 10),
            ("supply", 12., 11., 10),
            ("cooling", 48., 21., 10),
            ("turns", 48., 11., 13),
        ] {
            let mut q = p.clone();
            q.conditions.volts = voltage;
            q.conditions.cooling = cooling;
            q.design.turns = turns;
            let b = Assembly::new(&q.design, &q.conditions);
            let ev = Model::new(&b, &q.design, &q.conditions).evaluate(q.spec, true);
            println!(
                "  {which}: Kt {:.4} N·m/A · R {:.4} Ω · capacity {:.3} N·m · case {:.3} °C · {}",
                b.motor.kt,
                b.motor.resistance,
                ev.capacity,
                ev.continuous.temperature.case,
                verdict(&ev)
            );
        }
    }
    let mut p = Project::default();
    let run = search(&p, &stop, |_, _| {}).unwrap();
    println!(
        "Search · {} trials · {} screen passes · first screen {} ms · first detailed match {} ms · {} ms total",
        run.checked,
        run.passed,
        run.first_ms.unwrap(),
        run.first_verified_ms.unwrap(),
        run.ms
    );
    for x in &run.choices {
        println!(
            "  {} {:.2} mm {:.2} mm · {:.2} N·m/kg · {:.2}% · USD {:.2} · {}",
            x.design.family.name(),
            x.diameter,
            x.depth,
            x.eval.density,
            x.eval.efficiency * 100.,
            x.cost.unwrap(),
            verdict(&x.eval)
        )
    }
    for f in [Family::Planetary, Family::Cycloidal] {
        assert!(
            run.choices
                .iter()
                .any(|x| x.design.family == f && x.eval.passes())
        )
    }
    let actual = Project::load(Path::new("examples/formulated.steps")).unwrap();
    assert_eq!(run.choices[0].design, actual.design);
    println!("Winner matches the saved native recommendation.");
    let repeat = search(&p, &stop, |_, _| {}).unwrap();
    assert_eq!(
        run.choices.iter().map(|x| x.design).collect::<Vec<_>>(),
        repeat.choices.iter().map(|x| x.design).collect::<Vec<_>>()
    );
    p.spec.diameter = 50.;
    p.locks.motor = true;
    assert_eq!(
        p,
        Project::load(Path::new("examples/locked-miss.steps")).unwrap()
    );
    let miss = search(&p, &stop, |_, _| {}).unwrap();
    for x in miss.choices {
        assert!(!x.eval.passes());
        assert_eq!(x.design.radius, p.design.radius);
        println!("  Locked motor miss · {}", verdict(&x.eval));
    }
    p.spec.diameter = 112.;
    assert!(
        search(&p, &stop, |_, _| {}).unwrap().choices[0]
            .eval
            .passes()
    );
    println!("Locked radius retained after restoring the diameter limit.");
    let mut p = Project::default();
    let base = Assembly::new(&p.design, &p.conditions);
    let before = base.cost(&p.design, &p.conditions, &p.catalog);
    p.design.large_bearing = true;
    let large = Assembly::new(&p.design, &p.conditions);
    let after = large.cost(&p.design, &p.conditions, &p.catalog);
    println!(
        "Bearing · 6805 to 6806 · bore 25 → {} mm · mass {:+.4} kg · midpoint {:+.2} USD · {} → {} lines",
        p.design.bore(),
        large.mass - base.mass,
        after.total() - before.total(),
        before.lines.len(),
        after.lines.len()
    );
    p.design.sun = 20;
    p.design.planet = 34;
    for omit in [false, true] {
        p.conditions.omit_sun = omit;
        let a = Assembly::new(&p.design, &p.conditions);
        let cost = a.cost(&p.design, &p.conditions, &p.catalog);
        let line = cost.lines.iter().find(|l| l.group == Group::Input).unwrap();
        let eval = Model::new(&a, &p.design, &p.conditions).evaluate(p.spec, true);
        println!(
            "Sun · {} · {:.2} USD · capacity {:.3} N·m · {}",
            line.label,
            line.unit.unwrap(),
            eval.capacity,
            verdict(&eval)
        );
    }
    p.design.driver = Driver::Custom;
    p.design.custom.width = 51.;
    for tol in [0.08, 0.01] {
        p.conditions.process_mm = tol;
        let a = Assembly::new(&p.design, &p.conditions);
        let bill = a.cost(&p.design, &p.conditions, &p.catalog);
        println!(
            "Custom board · width {:.1} mm · {} unknown price · process ±{} mm · {} notes · conflicts {:?}",
            a.board.width,
            bill.unknown,
            tol,
            a.warnings.len(),
            a.issues
        );
    }
    p.design.custom.width = 140.;
    println!(
        "Oversize board · {:?}",
        Assembly::new(&p.design, &p.conditions).issues
    );
    p.design = Design {
        driver: Driver::Custom,
        turns: 7,
        ..Default::default()
    };
    p.spec = Spec {
        peak: 30.,
        continuous: 10.,
        speed: 300.,
        diameter: 100.,
        thickness: 45.,
    };
    p.conditions = Conditions {
        watts: 300.,
        ..Default::default()
    };
    let a = Assembly::new(&p.design, &p.conditions);
    let m = Model::new(&a, &p.design, &p.conditions);
    let ev = m.evaluate(p.spec, true);
    println!(
        "300 W supply · target {:.5} W · shaft {:.4} W at ambient · {}",
        p.spec.power(),
        ev.continuous.output,
        verdict(&ev)
    );
    let cancelled = AtomicBool::new(true);
    assert!(
        m.run(p.spec, 0.1, &cancelled).is_none() && search(&p, &cancelled, |_, _| {}).is_none()
    );
    println!("Both evaluators honor cancellation.");
}
