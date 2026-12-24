use bevy::platform::time::Instant;
use bevy::{prelude::*, tasks::AsyncComputeTaskPool};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use steps_core::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum View {
    #[default]
    Plan,
    Assembled,
    Internal,
    Motor,
    Cutaway,
    Exploded,
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Tab {
    #[default]
    Spec,
    Design,
    Parts,
    Sim,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum JobKind {
    Search,
    Fix,
    Sim,
}
enum Output {
    Search(Box<SearchResult>),
    Run(Box<Run>),
}
struct Pending {
    done: Option<Output>,
    progress: f32,
    preview: Option<Candidate>,
}
struct Job {
    kind: JobKind,
    apply_best: bool,
    rev: u64,
    stop: Arc<AtomicBool>,
    work: Arc<Mutex<Pending>>,
    start: Instant,
}

#[derive(Resource)]
pub struct Bench {
    pub cycle: [Clearance; 2],
    pub comparing: bool,
    pub editing: bool,
    pub alternatives: bool,
    pub exiting: bool,
    pub p: Project,
    pub a: Assembly,
    pub eval: Evaluation,
    pub cost: Cost,
    pub rev: u64,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub undo: Vec<Project>,
    pub redo: Vec<Project>,
    pub tab: Tab,
    pub view: View,
    pub selected: Option<Group>,
    pub isolated: Option<Group>,
    pub hidden: Vec<Group>,
    pub zoom: f32,
    pub yaw: f32,
    pub orbit: bool,
    pub pitch: f32,
    pub pan: Vec2,
    pub origin: Vec2,
    pub span: f32,
    pub separation: f32,
    pub cut_depth: f32,
    pub angle: f64,
    pub playing: bool,
    pub speed: f64,
    pub pick: Option<Vec2>,
    pub advanced: bool,
    pub results: Option<SearchResult>,
    pub run: Option<Run>,
    pub stale: bool,
    pub segment: Segment,
    pub playhead: f64,
    pub chart: usize,
    pub status: String,
    pub details: bool,
    pub confirm: Option<FileAction>,
    pub dialog: Option<DialogKind>,
    pub price_item: Option<String>,
    pub bom_filter: crate::bom::Filter,
    pub fix_ready: bool,
    pub show_fix: bool,
    job: Option<Job>,
    pub last_ms: u128,
    pub last_edit: Option<Instant>,
    pub last_design: Option<Design>,
    pub frame_ms: f32,
    pub frames: u32,
    pub pending_opt: Option<Instant>,
    pub autorank: bool,
}
#[derive(Copy, Clone, PartialEq)]
pub enum FileAction {
    Open,
    New,
    Quit,
}
pub const NEW_PROJECT: &str = "Joint 01.steps";
impl Default for Bench {
    fn default() -> Self {
        let p = Project::default();
        let a = Assembly::new(&p.design, &p.conditions);
        let cost = a.cost(&p.design, &p.conditions, &p.catalog);
        let eval = Model::new(&a, &p.design, &p.conditions).evaluate(p.spec, true);
        Self {
            cycle: a.gear.cycle(&p.design),
            comparing: false,
            editing: false,
            alternatives: false,
            exiting: false,
            p,
            a,
            eval,
            cost,
            rev: 0,
            path: None,
            dirty: false,
            undo: vec![],
            redo: vec![],
            tab: Tab::Design,
            view: View::Cutaway,
            selected: None,
            isolated: None,
            hidden: vec![],
            zoom: 1.,
            yaw: 1.74,
            orbit: false,
            pitch: -0.125,
            pan: Vec2::ZERO,
            origin: Vec2::splat(0.5),
            span: 0.18,
            separation: 0.55,
            cut_depth: 0.44,
            angle: 0.,
            playing: false,
            speed: 0.1,
            pick: None,
            advanced: false,
            results: None,
            run: None,
            stale: false,
            segment: Segment::Motion,
            playhead: 0.,
            chart: 0,
            status: "Local project".into(),
            details: false,
            confirm: None,
            dialog: None,
            price_item: None,
            bom_filter: Default::default(),
            fix_ready: false,
            show_fix: false,
            job: None,
            last_ms: 0,
            last_edit: None,
            last_design: None,
            frame_ms: 0.,
            frames: 0,
            pending_opt: None,
            autorank: true,
        }
    }
}
impl Bench {
    pub fn update_metrics(&mut self) {
        self.a = Assembly::new(&self.p.design, &self.p.conditions);
        self.cost = self
            .a
            .cost(&self.p.design, &self.p.conditions, &self.p.catalog);
        self.eval = Model::new(&self.a, &self.p.design, &self.p.conditions).evaluate(
            Spec {
                speed: self.p.spec.speed.clamp(0.1, 30000.),
                continuous: self.p.spec.continuous.clamp(0.01, 5000.),
                peak: self.p.spec.peak.clamp(0.01, 5000.),
                diameter: self.p.spec.diameter.max(1.),
                thickness: self.p.spec.thickness.max(1.),
            },
            true,
        );
        if self.last_design != Some(self.p.design) {
            self.cycle = self.a.gear.cycle(&self.p.design);
        }
        for c in self.cycle {
            if let Some(reason) = c.conflict() {
                self.eval.failures.push(reason)
            }
        }
        if let Some(err) = self.p.spec.errors() {
            self.eval.settled = false;
            self.eval.density = 0.;
            self.eval.failures = vec![err.to_string()]
        }
    }
    pub fn cancel(&mut self) {
        self.pending_opt = None;
        if let Some(job) = self.job.take() {
            job.stop.store(true, Ordering::Relaxed);
            self.status = "Cancelled".into()
        }
    }
    fn changed(&mut self) {
        self.cancel();
        self.rev += 1;
        self.dirty = true;
        self.results = None;
        self.fix_ready = false;
        self.show_fix = false;
        self.comparing = false;
        self.alternatives = false;
        self.stale = self.stale || self.run.is_some();
        self.run = None;
        self.playing = false;
        self.status = "Edited locally".into();
        self.update_metrics();
    }
    pub fn edited(&mut self, old: Project, coalesce: bool) {
        if self.p == old {
            return;
        }
        if self.p.spec != old.spec {
            self.p.spec.peak = self.p.spec.peak.max(self.p.spec.continuous);
        }
        let reopt = self.p.spec != old.spec && self.autorank;
        if !coalesce || self.last_edit.is_none_or(|i| i.elapsed().as_millis() > 450) {
            self.undo.push(old);
            if self.undo.len() > 64 {
                self.undo.remove(0);
            }
        }
        self.comparing = false;
        self.last_edit = if coalesce { Some(Instant::now()) } else { None };
        self.redo.clear();
        self.changed();
        if reopt && self.p.spec.errors().is_none() {
            self.pending_opt = Some(Instant::now())
        }
    }
    pub fn undo(&mut self, forward: bool) {
        if forward {
            if let Some(p) = self.redo.pop() {
                self.undo.push(std::mem::replace(&mut self.p, p));
                self.changed()
            }
        } else if let Some(p) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.p, p));
            self.changed()
        }
        self.last_edit = None;
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_path(&mut self, path: PathBuf) {
        let result = Project::load(&path);
        self.open_project(path, result)
    }
    pub fn open_project(&mut self, path: PathBuf, result: Result<Project, String>) {
        match result {
            Ok(p) => {
                *self = Self::default();
                self.p = p;
                self.path = Some(path);
                self.update_metrics();
                self.status = "Project loaded".into()
            }
            Err(e) => self.status = e,
        }
    }
    pub fn file(&mut self, action: FileAction, force: bool) {
        if self.dirty && !force {
            self.confirm = Some(action);
            return;
        }
        self.confirm = None;
        if action == FileAction::Quit {
            self.cancel();
            self.exiting = true;
            return;
        }
        if action == FileAction::New {
            self.cancel();
            *self = Self::default();
        } else {
            self.cancel();
            self.dialog = Some(DialogKind::Open);
        }
    }
    #[cfg(target_arch = "wasm32")]
    pub fn save(&mut self, save_as: bool) {
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or(NEW_PROJECT);
        match self
            .p
            .encode()
            .and_then(|data| crate::web::download(name, &data, save_as))
        {
            Ok(true) => {
                self.dirty = false;
                self.status = "Download requested".into();
                if let Some(next) = self.confirm.take() {
                    self.file(next, true);
                }
            }
            Ok(false) => self.status = "Download cancelled".into(),
            Err(e) => self.status = e,
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(&mut self, save_as: bool) {
        if let Some(path) = self.path.clone().filter(|_| !save_as) {
            self.write_file(path);
        } else {
            self.cancel();
            self.dialog = Some(DialogKind::Save);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn write_file(&mut self, path: PathBuf) {
        match self.p.save(&path) {
            Ok(()) => {
                self.path = Some(path);
                self.dirty = false;
                self.status = "Saved locally".into();
                if let Some(next) = self.confirm.take() {
                    self.file(next, true);
                }
            }
            Err(e) => self.status = e,
        }
    }
    pub fn job(&self) -> Option<JobKind> {
        self.job.as_ref().map(|j| j.kind)
    }
    pub fn progress(&self) -> (f32, Option<Candidate>) {
        self.job.as_ref().map_or((0., None), |j| {
            let w = j.work.lock().unwrap();
            (w.progress, w.preview.clone())
        })
    }
    pub fn auto_fix(&mut self) {
        if self.fix_ready {
            self.show_fix = true;
        } else {
            self.comparing = false;
            self.alternatives = false;
            self.start(JobKind::Fix);
        }
    }

    pub fn apply_proposal(&mut self) {
        if let Some(proposal) = self.results.as_ref().and_then(|r| r.proposal.clone()) {
            let prev = self.p.clone();
            self.p.spec = proposal.spec;
            self.p.design = proposal.design;
            self.edited(prev, false);
            self.pending_opt = None;
            self.eval = proposal.eval;
            self.status = "Alternative applied · Undo available".into();
        }
    }

    pub fn start(&mut self, kind: JobKind) {
        self.cancel();
        if let Err(e) = self.p.validate() {
            self.status = e;
            return;
        }
        self.playing = false;
        let stop = Arc::new(AtomicBool::new(false));
        let work = Arc::new(Mutex::new(Pending {
            done: None,
            progress: 0.,
            preview: None,
        }));
        let p = self.p.clone();
        let apply_best = !self.comparing;
        self.job = Some(Job {
            kind,
            apply_best,
            rev: self.rev,
            stop: stop.clone(),
            work: work.clone(),
            start: Instant::now(),
        });
        self.status = match kind {
            JobKind::Search | JobKind::Fix => "Searching designs",
            JobKind::Sim => "Simulating actuator",
        }
        .into();
        AsyncComputeTaskPool::get()
            .spawn(async move {
                let result = match kind {
                    JobKind::Search | JobKind::Fix => {
                        let progress = |f, c: Option<Candidate>| {
                            let mut w = work.lock().unwrap();
                            w.progress = f;
                            if c.is_some() {
                                w.preview = c
                            }
                        };
                        if apply_best {
                            solve(&p, &stop, progress)
                        } else {
                            search(&p, &stop, progress)
                        }
                    }
                    .map(Box::new)
                    .map(Output::Search),
                    JobKind::Sim => {
                        let a = Assembly::new(&p.design, &p.conditions);
                        Model::new(&a, &p.design, &p.conditions)
                            .run(p.spec, 0.1, &stop)
                            .map(Box::new)
                            .map(Output::Run)
                    }
                };
                if !stop.load(Ordering::Relaxed) {
                    work.lock().unwrap().done = result
                }
            })
            .detach()
    }
    pub fn select_candidate(&mut self, index: usize) {
        let Some(results) = self.results.take() else {
            return;
        };
        if let Some(x) = results.choices.get(index) {
            let comparing = self.comparing;
            let alternatives = self.alternatives;
            let prev = self.p.clone();
            self.p.design = x.design;
            self.edited(prev, false);
            self.eval = x.eval.clone();
            self.comparing = comparing;
            self.alternatives = alternatives;
            self.status = if x.eval.passes() {
                "Selected prediction"
            } else {
                "Exploring a near miss"
            }
            .into();
        }
        self.results = Some(results)
    }
    pub fn poll(&mut self) {
        if self
            .pending_opt
            .is_some_and(|i| i.elapsed().as_millis() > 450)
        {
            self.comparing = false;
            self.start(JobKind::Search)
        }
        let Some(j) = &self.job else { return };
        let Some(done) = j.work.lock().unwrap().done.take() else {
            return;
        };
        self.last_ms = j.start.elapsed().as_millis();
        let rev = j.rev;
        let apply_best = j.apply_best && !self.comparing;
        let manual = j.kind == JobKind::Fix;
        self.job = None;
        if self.rev != rev {
            return;
        }
        match done {
            Output::Search(r) => {
                let winner = r.winner();
                let msg = format!("{} trials · {} ms", r.checked, r.ms);
                self.results = Some(*r);
                self.fix_ready = apply_best && winner.is_none();
                if let Some(i) = winner {
                    if apply_best {
                        self.select_candidate(i);
                        self.status = format!("Design fitted · {msg}");
                    } else {
                        self.status = msg;
                    }
                } else {
                    self.status = "No match found".into();
                    self.show_fix = manual && apply_best;
                }
            }
            Output::Run(r) => {
                self.stale = false;
                self.eval = r.evaluation.clone();
                self.run = Some(*r);
                self.segment = Segment::Motion;
                self.tab = Tab::Sim;
                self.comparing = false;
                self.editing = false;
                self.advanced = false;
                self.alternatives = false;
                if self.view == View::Plan {
                    self.change_view(View::Internal);
                }
                self.playhead = 0.;
                self.playing = true;
                self.angle = 0.;
                self.status = format!("Simulation · {} ms", self.last_ms);
            }
        }
    }
    pub fn sample(&self) -> Option<Sample> {
        let run = self.run.as_ref()?;
        let seg = self.segment;
        let lo = run.trace.partition_point(|x| (x.segment as u8) < seg as u8);
        let end = run
            .trace
            .partition_point(|x| (x.segment as u8) <= seg as u8);
        if lo == end {
            return None;
        }
        let trace = &run.trace[lo..end];
        let t = trace.last()?.t * self.playhead;
        let k = trace.partition_point(|x| x.t < t).min(trace.len() - 1);
        let mut s = trace[k];
        if k > 0 {
            let a = trace[k - 1];
            let f = ((t - a.t) / (s.t - a.t).max(1e-9)).clamp(0., 1.);
            s.angle = a.angle + f * (s.angle - a.angle);
            s.t = t;
            // The cursor interpolates smooth channels. Hold commands and
            // limits on the left side of a discontinuous load step.
            if f < 1. && a.p.limit != s.p.limit {
                s.p.limit = a.p.limit;
            }
            let lerp = |x: f64, y: f64| x + f * (y - x);
            let ta = a.p.temperature;
            let tb = s.p.temperature;
            s.p.temperature = Temp {
                winding: lerp(ta.winding, tb.winding),
                iron: lerp(ta.iron, tb.iron),
                case: lerp(ta.case, tb.case),
            };
            s.p.rpm = lerp(a.p.rpm, s.p.rpm);
            if f < 1. && s.segment == Segment::Motion && a.t < 0.8 && s.t < 0.8 && trace[k].t >= 0.8
            {
                s.p = a.p;
                s.requested = a.requested;
            }
        }
        Some(s)
    }
    pub fn seek(&mut self, t: f64) {
        self.playhead = t.clamp(0., 1.);
        if !self.stale
            && let Some(s) = self.sample()
        {
            self.angle = s.angle
        }
    }
    pub fn frame(&mut self) {
        self.orbit = false;
        self.pan = Vec2::ZERO;
        self.zoom = 1.;
        self.yaw = match self.view {
            View::Exploded => 1.17,
            View::Cutaway => 1.74,
            _ => 0.65,
        };
        self.pitch = if self.view == View::Cutaway {
            -0.125
        } else if self.view == View::Exploded {
            0.18
        } else {
            0.36
        };
    }
    pub fn change_view(&mut self, v: View) {
        self.view = v;
        self.pick = None;
        self.hidden.clear();
        self.isolated = None;
        self.frame()
    }
    pub fn select(&mut self, g: Group) {
        self.playing = false;
        self.orbit = false;
        self.comparing = false;
        if self.view == View::Plan {
            match g {
                Group::Stator | Group::Rotor | Group::Magnet | Group::Winding => {
                    self.change_view(View::Motor)
                }
                Group::Board | Group::Bearing | Group::Shaft | Group::Fixing => {
                    self.change_view(View::Exploded)
                }
                _ => {}
            }
        }
        self.selected = Some(g);
        self.advanced = false;
        self.alternatives = false;
        self.editing = (self.tab == Tab::Design && self.editing)
            || matches!(
                g,
                Group::Magnet | Group::Shaft | Group::Fixing | Group::Bearing | Group::Board
            );
        self.tab = Tab::Design;
        self.hidden.retain(|&x| x != g);
        if self.isolated.is_some() {
            self.isolated = Some(g)
        }
    }
}
#[derive(Clone, Copy)]
pub enum DialogKind {
    Open,
    #[cfg(not(target_arch = "wasm32"))]
    Save,
}
#[cfg(not(target_arch = "wasm32"))]
type Picker = std::pin::Pin<Box<dyn Future<Output = Option<rfd::FileHandle>>>>;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct ProjectDialog(Option<(DialogKind, Picker)>);

/// AppKit requires sheets to be created on the main thread. Poll once each
/// frame so the event loop can deliver the completion without a blocking wait.
#[cfg(not(target_arch = "wasm32"))]
pub fn file_dialog(mut sheet: NonSendMut<ProjectDialog>, mut b: ResMut<Bench>) {
    if sheet.0.is_none()
        && let Some(kind) = b.dialog.take()
    {
        let dialog = rfd::AsyncFileDialog::new().add_filter("steps project", &["steps"]);
        let picker: Picker = match kind {
            DialogKind::Open => Box::pin(dialog.pick_file()),
            DialogKind::Save => Box::pin(dialog.set_file_name(NEW_PROJECT).save_file()),
        };
        sheet.0 = Some((kind, picker));
    }
    if let Some((kind, picker)) = sheet.0.as_mut()
        && let Some(result) = bevy::tasks::block_on(bevy::tasks::poll_once(picker.as_mut()))
    {
        if let Some(file) = result {
            let path = file.path().to_owned();
            match kind {
                DialogKind::Open => b.open_path(path),
                DialogKind::Save => b.write_file(path),
            }
        }
        sheet.0 = None;
    }
}

pub fn tick(mut b: ResMut<Bench>, time: Res<Time<Real>>) {
    b.poll();
    let dt = time.delta_secs_f64().min(0.1);
    b.frames += 1;
    if b.orbit {
        b.yaw = (b.yaw + 0.48 * dt as f32).rem_euclid(std::f32::consts::TAU)
    }
    b.frame_ms = b.frame_ms * 0.94 + dt as f32 * 60.;
    if b.playing {
        if b.tab == Tab::Sim && b.run.is_some() && !b.stale {
            let span = match b.segment {
                Segment::Motion => 2.,
                Segment::Burst => b.p.conditions.seconds,
                Segment::Sustained => 1.,
            };
            let f = b.playhead + dt * b.speed / span;
            b.seek(f);
            if f >= 1. {
                b.playing = false
            }
        } else {
            b.angle += dt * std::f64::consts::TAU * b.speed * 5.
        }
    }
}
