use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use web_time::Instant;

#[derive(Clone, Debug)]
pub struct Candidate {
    pub design: Design,
    pub eval: Evaluation,
    pub mass: f64,
    pub cost: Option<f64>,
    pub cost_range: Option<(f64, f64)>,
    pub diameter: f64,
    pub depth: f64,
    pub score: f64,
}
#[derive(Clone, Debug, Default)]
pub struct SearchResult {
    /// Kept separate from exact matches. Applying this requires user consent.
    pub proposal: Option<Proposal>,
    pub checked: usize,
    pub passed: usize,
    pub choices: Vec<Candidate>,
    pub ms: u128,
    pub first_ms: Option<u128>,
    pub first_verified_ms: Option<u128>,
}
#[derive(Clone, Debug)]
pub struct Proposal {
    pub spec: Spec,
    pub design: Design,
    pub eval: Evaluation,
}

impl SearchResult {
    pub fn winner(&self) -> Option<usize> {
        self.choices.iter().position(|c| c.eval.passes())
    }
}

fn cost_key(v: Option<f64>) -> f64 {
    v.unwrap_or(f64::INFINITY)
}
fn cmp(a: &Candidate, b: &Candidate) -> std::cmp::Ordering {
    a.eval
        .miss
        .total_cmp(&b.eval.miss)
        .then_with(|| ((b.score * 200.).round()).total_cmp(&(a.score * 200.).round()))
        .then_with(|| cost_key(a.cost).total_cmp(&cost_key(b.cost)))
        .then_with(|| b.score.total_cmp(&a.score))
}
fn dominates(a: &Candidate, b: &Candidate) -> bool {
    let (x, y) = (cost_key(a.cost), cost_key(b.cost));
    a.eval.passes()
        && a.eval.density >= b.eval.density
        && a.eval.efficiency >= b.eval.efficiency
        && x <= y
        && (x < y || a.eval.density > b.eval.density || a.eval.efficiency > b.eval.efficiency)
}
fn candidate(p: &Project, d: Design, full: bool) -> Option<Candidate> {
    let a = Assembly::new(&d, &p.conditions);
    let cost = if full {
        Some(a.cost(&d, &p.conditions, &p.catalog))
    } else {
        None
    };
    let model = Model::new(&a, &d, &p.conditions);
    let mut eval = model.evaluate(p.spec, full);
    if !eval.passes() && !full {
        return None;
    }
    if !full {
        eval.capacity = model.continuous_limit(p.spec.speed);
    }
    eval.density = eval.capacity / a.mass;
    let score = 0.5 * (eval.density / (eval.density + 4.) + eval.efficiency);
    let bill = cost.unwrap_or_else(|| a.cost(&d, &p.conditions, &p.catalog));
    Some(Candidate {
        design: d,
        eval,
        score,
        mass: a.mass,
        diameter: a.diameter,
        depth: a.depth,
        cost: (bill.unknown == 0).then(|| bill.total()),
        cost_range: (bill.unknown == 0).then_some((bill.low, bill.high)),
    })
}
/// A fixed sequence, independent of worker timing. Sample across discrete choices,
/// then refine the best designs at adjacent windings and radial dimensions.
pub fn search(
    p: &Project,
    cancel: &AtomicBool,
    mut progress: impl FnMut(f32, Option<Candidate>),
) -> Option<SearchResult> {
    sample(p, cancel, false, None, &mut progress)
}

/// Keep Compare reproducible. A failed target search gets a wider second pass,
/// then an optional, independently simulated change to the user's requirements.
pub fn solve(
    p: &Project,
    cancel: &AtomicBool,
    mut progress: impl FnMut(f32, Option<Candidate>),
) -> Option<SearchResult> {
    let start = Instant::now();
    let mut pool = Alternatives::default();
    let first = sample(p, cancel, false, Some(&mut pool), |f, c| {
        progress(f * 0.4, c)
    })?;
    if first.winner().is_some() {
        progress(1., None);
        return Some(first);
    }
    let mut out = sample(p, cancel, true, Some(&mut pool), |f, c| {
        progress(0.4 + 0.55 * f, c)
    })?;
    if out.winner().is_none() {
        pool.resize.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.proposal = propose(p, cancel, pool.resize, pool.within);
    }
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    progress(1., None);
    out.checked += first.checked;
    out.passed += first.passed;
    out.first_ms = first
        .first_ms
        .or_else(|| out.first_ms.map(|ms| ms + first.ms));
    out.first_verified_ms = out.first_verified_ms.map(|ms| ms + first.ms);
    for x in first.choices {
        if let Some(y) = out
            .choices
            .iter_mut()
            .find(|y| y.design.family == x.design.family)
            && !y.eval.passes()
            && cmp(&x, y).is_lt()
        {
            *y = x;
        }
    }
    out.choices.sort_by(cmp);
    out.ms = start.elapsed().as_millis();
    Some(out)
}

#[derive(Default)]
struct Alternatives {
    resize: Vec<(f64, Design)>,
    within: Vec<Design>,
}

fn sample(
    p: &Project,
    cancel: &AtomicBool,
    extended: bool,
    mut alternatives: Option<&mut Alternatives>,
    mut progress: impl FnMut(f32, Option<Candidate>),
) -> Option<SearchResult> {
    let clock = Instant::now();
    let l = p.locks;
    let mut out = SearchResult::default();
    let mut trays: [Vec<Candidate>; 2] = Default::default();
    let mut nearest: [Option<Candidate>; 2] = [None, None];
    let mut state = 0x8ef1e6b2043f5191u64;
    let mut pick = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        // Reduce before narrowing so wasm32 samples the same designs as native.
        (state % n as u64) as usize
    };
    let families = if l.family || l.reducer {
        vec![p.design.family]
    } else {
        vec![Family::Planetary, Family::Cycloidal]
    };
    let count = if l.motor && l.reducer && l.winding {
        32
    } else if extended {
        14400
    } else {
        7200
    };
    for family in families.iter().copied() {
        let idx = family as usize;
        let bin = &mut trays[idx];
        let mut base = p.design;
        base.family = family;
        let mut previewed = false;
        let mut check = |d: Design, bin: &mut Vec<Candidate>, near: &mut Option<Candidate>| {
            out.checked += 1;
            let a = Assembly::new(&d, &p.conditions);
            let model = Model::new(&a, &d, &p.conditions);
            let eval = model.evaluate(p.spec, false);
            if let Some(pool) = alternatives.as_deref_mut()
                && a.issues.is_empty()
                && !eval.passes()
            {
                if a.diameter <= p.spec.diameter && a.depth <= p.spec.thickness {
                    pool.within.push(d);
                } else if eval.settled && eval.peak.limit.is_empty() {
                    let penalty = (a.diameter / p.spec.diameter - 1.).max(0.)
                        + (a.depth / p.spec.thickness - 1.).max(0.);
                    pool.resize.push((penalty, d));
                }
            }
            if eval.passes() {
                if let Some(x) = candidate(p, d, false) {
                    out.passed += 1;
                    if !previewed {
                        previewed = true;
                        out.first_ms.get_or_insert(clock.elapsed().as_millis());
                        progress(0., Some(x.clone()))
                    }
                    if !bin.iter().any(|q| q.design == d) {
                        bin.push(x)
                    }
                }
            } else if near.as_ref().is_none_or(|x| eval.miss < x.eval.miss) {
                *near = candidate(p, d, true);
            }
            if out.checked % 256 == 0 {
                progress(
                    (out.checked as f32 / (families.len() * (count + 800)) as f32).min(0.96),
                    None,
                )
            }
        };
        check(base, bin, &mut nearest[idx]);
        for _ in 0..count {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let mut d = base;
            if !l.board && d.driver != Driver::Custom {
                d.driver = if p.conditions.volts <= 44. {
                    [Driver::R4, Driver::N1][pick(2)]
                } else {
                    Driver::N1
                }
            }
            // Placement is a customer choice. Never externalize a board to win on size.
            if !l.bearing {
                d.large_bearing = pick(5) == 0
            }
            if !l.motor {
                let (slots, poles) =
                    [(12, 14), (12, 10), (18, 16), (18, 20), (24, 22), (24, 26)][pick(6)];
                d.slots = slots;
                d.poles = poles;
                d.radius = (poles as f64 * 10.15 / std::f64::consts::TAU)
                    .ceil()
                    .max(28.)
                    + pick(15) as f64;
                d.stack = [10, 20, 30, 40][pick(4)];
                d.gap = [0.4, 0.55, 0.7][pick(3)];
            }
            if !l.winding {
                d.turns = (4 + pick(19)) as u32;
                d.awg = [20, 22, 24][pick(3)];
                d.strands = (1 + pick(5)) as u32;
                d.delta = pick(4) == 0;
            }
            if !l.reducer {
                match family {
                    Family::Planetary => {
                        let (s, g) = [
                            (18, 36),
                            (18, 27),
                            (18, 30),
                            (20, 28),
                            (20, 34),
                            (24, 30),
                            (18, 39),
                            (21, 33),
                        ][pick(8)];
                        d.sun = s;
                        d.planet = g;
                        d.planets = 3;
                        d.module_mm = [0.8, 1., 1.25][pick(3)];
                        d.face = [8., 10.][pick(2)]
                    }
                    Family::Cycloidal => {
                        d.lobes = (5 + pick(6)) as u32;
                        d.pin_circle = [72., 76., 80., 84., 90., 96.][pick(6)];
                        d.disc = [9., 10.][pick(2)];
                        d.eccentric = [1.2, 1.45, 1.7, 2.][pick(4)];
                    }
                }
            }
            if extended {
                if !l.motor {
                    let room = (p.spec.diameter * 0.5 - d.wall - 9.).clamp(27., 80.);
                    d.radius = 27. + (room - 27.) * pick(101) as f64 / 100.;
                }
                if !l.winding {
                    d.turns = 1 + pick(32) as u32;
                    d.strands = 1 + pick(7) as u32;
                }
                if !l.reducer {
                    match family {
                        Family::Planetary => {
                            d.face = (7 + pick(5)) as f64;
                            d.backlash = 0.12;
                            d.module_mm = [0.8, 0.9, 1., 1.1, 1.25, 1.5][pick(6)];
                        }
                        Family::Cycloidal => {
                            d.lobes = 4 + pick(13) as u32;
                            d.pin_circle = (70 + 2 * pick(33)) as f64;
                            d.relief = 0.08;
                            d.disc = (9 + pick(3)) as f64;
                        }
                    }
                }
            }
            check(d, bin, &mut nearest[idx]);
        }
        bin.sort_by(cmp);
        let leaders: Vec<_> = bin
            .iter()
            .take(14)
            .map(|x| x.design)
            .chain(nearest[idx].as_ref().map(|x| x.design))
            .collect();
        for mut d in leaders {
            let initial = d;
            for turns in -2..=2 {
                for r in [-1.5, -0.5, 0., 0.5, 1.5] {
                    if cancel.load(Ordering::Relaxed) {
                        return None;
                    }
                    if !l.winding {
                        d.turns = (initial.turns as i32 + turns).clamp(1, 60) as u32
                    }
                    if !l.motor {
                        d.radius = (initial.radius + r).clamp(27., 80.)
                    }
                    if d != initial {
                        check(d, bin, &mut nearest[idx])
                    }
                }
            }
        }
        bin.sort_by(cmp);
    }
    for (idx, bin) in trays.iter().enumerate() {
        // Keep each architecture visible even if one dominates the other.
        let mut verified = Vec::new();
        // Verify the score leader first, then give the user meaningful price
        // and efficiency alternatives instead of three adjacent windings.
        let mut order = Vec::new();
        if !bin.is_empty() {
            order.push(0);
            if let Some((i, _)) = bin
                .iter()
                .enumerate()
                .filter(|(_, x)| x.cost.is_some())
                .min_by(|(_, a), (_, b)| cost_key(a.cost).total_cmp(&cost_key(b.cost)))
            {
                order.push(i)
            }
            if let Some((i, _)) = bin
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.eval.efficiency.total_cmp(&b.eval.efficiency))
            {
                order.push(i)
            }
        }
        let mut failed = vec![false; bin.len()];
        let mut seen = vec![false; bin.len()];
        let mut has_leader = false;
        for (i, priority) in order
            .into_iter()
            .map(|i| (i, true))
            .chain((0..bin.len()).map(|i| (i, false)))
        {
            if seen[i] {
                continue;
            }
            let candidate = &bin[i];
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            if bin
                .iter()
                .enumerate()
                .any(|(j, x)| !failed[j] && dominates(x, candidate))
            {
                continue;
            }
            seen[i] = true;
            let d = &candidate.design;
            let a = Assembly::new(d, &p.conditions);
            let trace = Model::new(&a, d, &p.conditions).run(p.spec, 0.1, cancel)?;
            if trace.evaluation.passes() {
                let mut x = candidate.clone();
                x.eval = trace.evaluation;
                out.first_verified_ms
                    .get_or_insert(clock.elapsed().as_millis());
                if i == 0 || !priority {
                    has_leader = true
                }
                verified.push(x);
                if verified.len() >= 3 && has_leader {
                    break;
                }
            } else {
                failed[i] = true;
                if !verified.is_empty() {
                    continue;
                }
                let mut x = candidate.clone();
                x.eval = trace.evaluation;
                x.eval.miss = x.eval.miss.max(0.01);
                nearest[idx] = Some(x);
            }
        }
        if verified.is_empty() {
            if let Some(x) = nearest[idx].take() {
                out.choices.push(x)
            }
        } else {
            verified.sort_by(cmp);
            out.choices.extend(verified.into_iter().take(3))
        }
    }
    out.choices.sort_by(cmp);
    out.ms = clock.elapsed().as_millis();
    progress(1., None);
    Some(out)
}

// Prefer keeping both torques and speed. Otherwise stay inside the original
// envelope and try to retain peak before lowering both torque requirements.
fn propose(
    p: &Project,
    cancel: &AtomicBool,
    resize: Vec<(f64, Design)>,
    within: Vec<Design>,
) -> Option<Proposal> {
    let verify = |m: &Model, spec: Spec| {
        let eval = m.run(spec, 0.1, cancel)?.evaluation;
        eval.passes().then_some(Proposal {
            design: *m.d,
            spec,
            eval,
        })
    };
    for (_, d) in resize.into_iter().take(48) {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let a = Assembly::new(&d, &p.conditions);
        let spec = Spec {
            diameter: p.spec.diameter.max((a.diameter * 10.).ceil() / 10.),
            thickness: p.spec.thickness.max((a.depth * 10.).ceil() / 10.),
            ..p.spec
        };
        if spec.errors().is_none()
            && let Some(proposal) = verify(&Model::new(&a, &d, &p.conditions), spec)
        {
            return Some(proposal);
        }
    }
    if drive_ceiling(p).is_none_or(|w| w < shaft_power(0.01, p.spec.speed)) {
        return None;
    }
    for keep_peak in [true, false] {
        let mut best = None;
        let mut floor = 0.01;
        for d in &within {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let a = Assembly::new(d, &p.conditions);
            let m = Model::new(&a, d, &p.conditions);
            if !m.equilibrium(floor, p.spec.speed).1 {
                continue;
            }
            let continuous =
                ((m.continuous_limit(p.spec.speed) * 100.).floor() / 100.).min(p.spec.continuous);
            if continuous < floor {
                continue;
            }
            let spec = Spec {
                continuous,
                peak: if keep_peak { p.spec.peak } else { continuous },
                ..p.spec
            };
            if spec != p.spec
                && m.evaluate(spec, false).passes()
                && let Some(proposal) = verify(&m, spec)
            {
                best = Some(proposal);
                floor = continuous + 0.005;
                if floor > p.spec.continuous {
                    break;
                }
            }
        }
        if let Some(mut option) = best {
            if !keep_peak {
                // Preserve as much of the burst requirement as this design can deliver.
                let a = Assembly::new(&option.design, &p.conditions);
                let m = Model::new(&a, &option.design, &p.conditions);
                let mut lo = option.spec.peak;
                let mut hi = p.spec.peak;
                while hi - lo > 0.01 {
                    if cancel.load(Ordering::Relaxed) {
                        return None;
                    }
                    let peak = ((lo + hi) * 50.).floor() / 100.;
                    if peak <= lo {
                        break;
                    }
                    let trial = Spec {
                        peak,
                        ..option.spec
                    };
                    if m.evaluate(trial, false).passes() {
                        lo = peak;
                    } else {
                        hi = peak;
                    }
                }
                if let Some(better) = verify(
                    &m,
                    Spec {
                        peak: lo,
                        ..option.spec
                    },
                ) {
                    option = better;
                }
            }
            return Some(option);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resizing_is_an_opt_in_proposal_and_respects_locks() {
        let mut p = Project::default();
        p.spec.diameter = 50.;
        p.locks = Locks {
            family: true,
            reducer: true,
            board: true,
            bearing: true,
            motor: true,
            winding: true,
        };
        let cancel = AtomicBool::new(false);
        let result = solve(&p, &cancel, |_, _| {}).unwrap();
        assert!(result.winner().is_none());
        let change = result.proposal.unwrap();
        assert_eq!(change.design, p.design);
        assert!(change.eval.passes());
        assert!(change.spec.diameter > 50.);
        assert_eq!(
            Spec {
                diameter: 50.,
                ..change.spec
            },
            p.spec
        );
        cancel.store(true, Ordering::Relaxed);
        assert!(solve(&p, &cancel, |_, _| {}).is_none());
    }
    #[test]
    fn controller_ceiling_respects_bus_and_custom_controller() {
        let mut p = Project::default();
        assert!((drive_ceiling(&p).unwrap() - 355.417).abs() < 0.01);
        p.conditions.volts = 55.;
        assert!(drive_ceiling(&p).is_none());
        p.design.driver = Driver::Custom;
        p.design.custom.vmax = 60.;
        p.conditions.watts = 100.;
        assert_eq!(drive_ceiling(&p), Some(100. * (1. - p.design.custom.loss)));
    }
}
