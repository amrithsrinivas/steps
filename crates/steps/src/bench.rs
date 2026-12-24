use bevy::{prelude::*, tasks::AsyncComputeTaskPool};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
use steps_core::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum View {
    Assembled,
    #[default]
    Internal,
    Motor,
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
    Sim,
}
enum Output {
    Search(SearchResult),
    Run(Box<Run>),
}
struct Pending {
    done: Option<Output>,
    progress: f32,
    preview: Option<Candidate>,
}
struct Job {
    kind: JobKind,
    rev: u64,
    stop: Arc<AtomicBool>,
    work: Arc<Mutex<Pending>>,
    start: Instant,
}

#[derive(Resource)]
pub struct Bench {
    pub cycle: [Clearance; 2],
    pub comparing: bool,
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
impl Default for Bench {
    fn default() -> Self {
        let p = Project::default();
        let a = Assembly::new(&p.design, &p.conditions);
        let cost = a.cost(&p.design, &p.conditions, &p.catalog);
        let eval = Model::new(&a, &p.design, &p.conditions).evaluate(p.spec, true);
        Self {
            cycle: a.gear.cycle(&p.design),
            comparing: false,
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
            tab: Tab::Spec,
            view: View::Internal,
            selected: None,
            isolated: None,
            hidden: vec![],
            zoom: 1.,
            yaw: 0.65,
            orbit: false,
            pitch: 0.36,
            pan: Vec2::ZERO,
            origin: Vec2::splat(0.5),
            span: 0.18,
            separation: 1.,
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
        let reopt = self.p.spec != old.spec && self.autorank && self.tab == Tab::Spec;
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
    pub fn open_path(&mut self, path: PathBuf) {
        match Project::load(&path) {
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
    pub fn save(&mut self, save_as: bool) {
        if let Some(path) = self.path.clone().filter(|_| !save_as) {
            self.write_file(path);
        } else {
            self.cancel();
            self.dialog = Some(DialogKind::Save);
        }
    }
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
        self.job = Some(Job {
            kind,
            rev: self.rev,
            stop: stop.clone(),
            work: work.clone(),
            start: Instant::now(),
        });
        self.status = match kind {
            JobKind::Search => "Searching designs",
            JobKind::Sim => "Simulating actuator",
        }
        .into();
        AsyncComputeTaskPool::get()
            .spawn(async move {
                let result = match kind {
                    JobKind::Search => search(&p, &stop, |f, c| {
                        let mut w = work.lock().unwrap();
                        w.progress = f;
                        if c.is_some() {
                            w.preview = c
                        }
                    })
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
            let prev = self.p.clone();
            self.p.design = x.design;
            self.edited(prev, false);
            self.eval = x.eval.clone();
            self.comparing = comparing;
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
        self.job = None;
        if self.rev != rev {
            return;
        }
        match done {
            Output::Search(r) => {
                let pass = r.choices.first().is_some_and(|x| x.eval.passes());
                let msg = format!("{} trials · {} ms", r.checked, r.ms);
                self.results = Some(r);
                if pass {
                    self.select_candidate(0);
                    self.status = msg
                } else {
                    self.status = "No match in search range".into()
                }
            }
            Output::Run(r) => {
                self.stale = false;
                self.eval = r.evaluation.clone();
                self.run = Some(*r);
                self.segment = Segment::Motion;
                self.tab = Tab::Sim;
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
        self.yaw = if self.view == View::Exploded {
            1.08
        } else {
            0.65
        };
        self.pitch = 0.36;
    }
    pub fn change_view(&mut self, v: View) {
        self.view = v;
        self.hidden.clear();
        self.isolated = None;
        self.frame()
    }
    pub fn select(&mut self, g: Group) {
        self.playing = false;
        self.orbit = false;
        self.selected = Some(g);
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
    Save,
}
type Picker = std::pin::Pin<Box<dyn Future<Output = Option<rfd::FileHandle>>>>;

#[derive(Default)]
pub struct ProjectDialog(Option<(DialogKind, Picker)>);

/// AppKit requires sheets to be created on the main thread. Poll once each
/// frame so the event loop can deliver the completion without a blocking wait.
pub fn file_dialog(mut sheet: NonSendMut<ProjectDialog>, mut b: ResMut<Bench>) {
    if sheet.0.is_none()
        && let Some(kind) = b.dialog.take()
    {
        let dialog = rfd::AsyncFileDialog::new().add_filter("steps project", &["steps"]);
        let picker: Picker = match kind {
            DialogKind::Open => Box::pin(dialog.pick_file()),
            DialogKind::Save => Box::pin(dialog.set_file_name("actuator.steps").save_file()),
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
