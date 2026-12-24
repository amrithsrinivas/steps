//! SI calculations and editable shop dimensions. Length fields in project files are
//! millimeters, winding constants use phase RMS (line RMS for delta), speeds rpm.
mod clearance;
mod drive;
mod project;
mod reducer;
pub use clearance::*;
mod assembly;
mod search;
mod sim;
pub use {assembly::*, drive::*, project::*, reducer::*, search::*, sim::*};
pub const RPM: f64 = std::f64::consts::TAU / 60.;
pub const MM: f64 = 0.001;
pub fn shaft_power(torque_nm: f64, rpm: f64) -> f64 {
    torque_nm * rpm * RPM
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_bytes_round_trip_and_validate_before_use() {
        let mut project = Project::default();
        let data = project.encode().unwrap();
        assert_eq!(Project::decode(&data).unwrap(), project);
        assert!(Project::decode(&data[..data.len() / 2]).is_err());
        assert!(
            Project::decode(&vec![b' '; Project::MAX_BYTES + 1])
                .unwrap_err()
                .contains("4 MiB")
        );
        project.schema += 1;
        assert!(project.encode().is_err());
        assert!(Project::decode(&serde_json::to_vec(&project).unwrap()).is_err());
    }

    #[test]
    fn initial_operating_points() {
        let p = Project::default();
        for family in [Family::Planetary, Family::Cycloidal] {
            let d = Design { family, ..p.design };
            let a = Assembly::new(&d, &p.conditions);
            let e = Model::new(&a, &d, &p.conditions).evaluate(p.spec, true);
            let cycle = a.gear.cycle(&d);
            assert!(
                (a.gear.output(6. * std::f64::consts::TAU) / std::f64::consts::TAU
                    - if family == Family::Planetary { 1. } else { -1. })
                .abs()
                    < 1e-10
            );
            assert!(cycle.iter().all(|c| c.gap > 0.));
            assert!(e.passes(), "{:?}", e.failures);
        }
    }
    #[test]
    fn independent_shaft_power_limit() {
        let s = Spec {
            peak: 30.,
            continuous: 10.,
            speed: 300.,
            diameter: 100.,
            thickness: 45.,
        };
        assert!((s.power() - 314.15926536).abs() < 1e-6);
        let d = Design {
            driver: Driver::Custom,
            turns: 7,
            ..Design::default()
        };
        let c = Conditions {
            watts: 300.,
            ..Conditions::default()
        };
        let a = Assembly::new(&d, &c);
        let m = Model::new(&a, &d, &c);
        let p = m.point(10., 300., Temp::at(25.), false);
        assert_eq!(p.limit, "Supply power");
        assert!(p.output < p.watts && p.watts <= 300.0001);
        assert!(!m.evaluate(s, true).settled);
    }
    #[test]
    fn winding_and_termination_conventions() {
        for (slots, poles) in [(12, 10), (12, 14), (18, 16), (18, 20), (24, 22), (24, 26)] {
            let (pattern, k) = winding(slots, poles);
            assert!(k > 0.9 && k <= 1.);
            for phase in 1..=3 {
                assert_eq!(
                    pattern.iter().filter(|p| p.abs() == phase).count() as u32,
                    slots / 3
                )
            }
        }
        let star = Motor::new(&Design::default());
        let delta = Motor::new(&Design {
            delta: true,
            ..Default::default()
        });
        assert!((star.kt / delta.kt - 3f64.sqrt()).abs() < 1e-8);
        assert!((star.resistance / delta.resistance - 3.).abs() < 1e-8);
    }
    #[test]
    fn thermal_and_motion_convergence() {
        let p = Project::default();
        let stop = std::sync::atomic::AtomicBool::new(false);
        for family in [Family::Planetary, Family::Cycloidal] {
            let d = Design { family, ..p.design };
            let a = Assembly::new(&d, &p.conditions);
            let m = Model::new(&a, &d, &p.conditions);
            let coarse = m.run(p.spec, 0.1, &stop).unwrap();
            let fine = m.run(p.spec, 0.05, &stop).unwrap();
            assert_eq!(coarse.evaluation.passes(), fine.evaluation.passes());
            for seg in [Segment::Sustained, Segment::Burst, Segment::Motion] {
                let end = |r: &Run| r.trace.iter().rev().find(|x| x.segment == seg).unwrap().p;
                let (x, y) = (end(&coarse), end(&fine));
                assert!(x.temperature.diff(y.temperature) < 0.02 && (x.rpm - y.rpm).abs() < 0.01);
                assert!((x.torque - y.torque).abs() < 0.001);
                if seg == Segment::Burst {
                    assert!(x.efficiency().is_none() && x.watts > 0.)
                }
            }
            for run in [coarse, fine] {
                assert!(run.energy.residual().abs() < run.energy.input * 0.005);
                assert!(run.motion_energy_error < 1e-5 && run.residual < 1e-5);
            }
        }
    }
}
