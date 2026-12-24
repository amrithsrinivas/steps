use super::*;
use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Part {
    pub id: String,
    pub name: String,
    pub supplier: String,
    pub fit: String,
    pub url: String,
    pub price: Option<f64>,
    pub basis: String,
    pub mesh: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Catalog {
    pub revision: String,
    pub observed: String,
    pub currency: String,
    pub basis: String,
    pub items: Vec<Part>,
}
impl Default for Catalog {
    fn default() -> Self {
        serde_json::from_str(include_str!("../../../assets/catalog/parts.json"))
            .expect("embedded catalog")
    }
}
impl Catalog {
    pub fn part(&self, id: &str) -> &Part {
        self.items
            .iter()
            .find(|p| p.id == id)
            .expect("validated part")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spec {
    pub peak: f64,
    pub continuous: f64,
    pub speed: f64,
    pub diameter: f64,
    pub thickness: f64,
}
impl Default for Spec {
    fn default() -> Self {
        Self {
            peak: 9.,
            continuous: 3.,
            speed: 180.,
            diameter: 112.,
            thickness: 88.,
        }
    }
}
impl Spec {
    pub fn power(&self) -> f64 {
        shaft_power(self.continuous, self.speed)
    }
    pub fn errors(&self) -> Option<&'static str> {
        if [
            self.peak,
            self.continuous,
            self.speed,
            self.diameter,
            self.thickness,
        ]
        .iter()
        .any(|x| !x.is_finite() || *x <= 0. || *x > 1e6)
        {
            return Some("Enter positive values up to 1,000,000 in every field.");
        }
        if self.peak > 5000.
            || self.continuous > 5000.
            || self.continuous < 0.01
            || self.peak < 0.01
        {
            return Some("Enter each torque between 0.01 and 5,000 N·m.");
        }
        if !(0.1..=30000.).contains(&self.speed) {
            return Some("Enter loaded speed between 0.1 and 30,000 rpm.");
        }
        if !(1.0..=600.).contains(&self.diameter) || !(1.0..=600.).contains(&self.thickness) {
            return Some("Enter a diameter and thickness from 1 to 600 mm.");
        }
        if self.peak < self.continuous {
            return Some("Peak torque must be at least the continuous torque.");
        }
        None
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Conditions {
    pub volts: f64,
    pub watts: f64,
    pub current: f64,
    pub ambient: f64,
    pub cooling: f64,
    pub mount: f64,
    pub seconds: f64,
    pub peak_rpm: f64,
    pub warm: bool,
    pub initial: f64,
    pub winding_limit: f64,
    pub load_inertia: f64,
    pub radial_load: f64,
    pub axial_load: f64,
    pub quantity: u32,
    pub process_mm: f64,
    pub labor: f64,
    pub custom_factor: f64,
    pub omit_sun: bool,
}
impl Default for Conditions {
    fn default() -> Self {
        Self {
            volts: 48.,
            watts: 1200.,
            current: 45.,
            ambient: 25.,
            cooling: 11.,
            mount: 0.,
            seconds: 1.,
            peak_rpm: 0.,
            warm: true,
            initial: 25.,
            winding_limit: 125.,
            load_inertia: 0.012,
            radial_load: 80.,
            axial_load: 20.,
            quantity: 1,
            process_mm: 0.08,
            labor: 30.,
            custom_factor: 1.,
            omit_sun: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum Driver {
    #[default]
    N1,
    R4,
    Custom,
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub width: f64,
    pub length: f64,
    pub height: f64,
    pub pattern: [f64; 2],
    pub connector: f64,
    pub vmin: f64,
    pub vmax: f64,
    pub rms: f64,
    pub pulse: f64,
    pub pulse_time: f64,
    pub power: f64,
    pub loss: f64,
    pub price: Option<f64>,
    pub mass: f64,
}
impl Default for Board {
    fn default() -> Self {
        Self {
            width: 46.,
            length: 46.,
            height: 8.,
            pattern: [38., 38.],
            connector: 3.,
            vmin: 10.,
            vmax: 54.,
            rms: 9. / 2f64.sqrt(),
            pulse: 100. / 2f64.sqrt(),
            pulse_time: 1.,
            power: 2000.,
            loss: 0.025,
            price: None,
            mass: 0.016,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub enum Family {
    #[default]
    Planetary,
    Cycloidal,
}
impl Family {
    pub fn name(self) -> &'static str {
        match self {
            Self::Planetary => "Planetary",
            Self::Cycloidal => "Cycloidal",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Design {
    pub family: Family,
    pub driver: Driver,
    pub custom: Board,
    pub external: bool,
    pub radius: f64,
    pub stack: u32,
    pub slots: u32,
    pub poles: u32,
    pub gap: f64,
    pub turns: u32,
    pub strands: u32,
    pub awg: u32,
    pub delta: bool,
    pub wall: f64,
    pub sun: u32,
    pub planet: u32,
    pub planets: u32,
    pub module_mm: f64,
    pub face: f64,
    pub backlash: f64,
    pub lobes: u32,
    pub eccentric: f64,
    pub pin_circle: f64,
    pub disc: f64,
    pub relief: f64,
    pub large_bearing: bool,
}
impl Default for Design {
    fn default() -> Self {
        Self {
            family: Family::Planetary,
            driver: Driver::N1,
            custom: Board {
                vmax: 56.,
                rms: 16.,
                pulse: 40.,
                ..Default::default()
            },
            external: false,
            radius: 39.,
            stack: 20,
            slots: 18,
            poles: 20,
            gap: 0.55,
            turns: 10,
            strands: 3,
            awg: 22,
            delta: false,
            wall: 2.5,
            sun: 18,
            planet: 36,
            planets: 3,
            module_mm: 1.,
            face: 10.,
            backlash: 0.12,
            lobes: 6,
            eccentric: 1.45,
            pin_circle: 80.,
            disc: 9.,
            relief: 0.08,
            large_bearing: false,
        }
    }
}
impl Design {
    pub fn board(&self) -> Board {
        match self.driver {
            Driver::Custom => self.custom,
            Driver::N1 => Board::default(),
            Driver::R4 => Board {
                length: 53.,
                height: 10.,
                vmax: 44.,
                rms: 12. / 2f64.sqrt(),
                power: 900.,
                mass: 0.019,
                pattern: [38., 45.],
                ..Board::default()
            },
        }
    }
    pub fn bore(&self) -> f64 {
        if self.large_bearing { 30. } else { 25. }
    }
    pub fn stack_mm(&self) -> f64 {
        self.stack as f64
    }
    pub fn reducer(&self) -> Reducer {
        Reducer::new(self)
    }
    pub fn wire(&self) -> f64 {
        0.127 * 92_f64.powf((36. - self.awg as f64) / 39.)
    }
    pub fn stock(&self, c: &Conditions) -> bool {
        self.family == Family::Planetary
            && self.sun == 20
            && (self.module_mm - 1.).abs() < 1e-6
            && (self.face - 10.).abs() < 1e-6
            && (0.08..=0.18).contains(&self.backlash)
            && !c.omit_sun
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Locks {
    pub family: bool,
    pub motor: bool,
    pub winding: bool,
    pub reducer: bool,
    pub bearing: bool,
    pub board: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub schema: u32,
    pub model: String,
    pub spec: Spec,
    pub conditions: Conditions,
    pub design: Design,
    pub locks: Locks,
    pub catalog: Catalog,
}
pub const MODEL: &str = "radial-1.0";
impl Default for Project {
    fn default() -> Self {
        Self {
            schema: 1,
            model: MODEL.into(),
            spec: Spec::default(),
            conditions: Conditions::default(),
            design: Design::default(),
            locks: Locks::default(),
            catalog: Catalog::default(),
        }
    }
}

fn sane(xs: &[(f64, f64, f64)]) -> bool {
    xs.iter().all(|&(x, min, max)| (min..=max).contains(&x))
}
impl Project {
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != 1 || self.model != MODEL {
            return Err("Unsupported project or model version. Original left unchanged.".into());
        }
        if let Some(e) = self.spec.errors() {
            return Err(e.into());
        }
        let d = self.design;
        let c = self.conditions;
        let b = d.custom;
        if ![12, 18, 24].contains(&d.slots)
            || ![20, 22, 24].contains(&d.awg)
            || ![10, 20, 30, 40].contains(&d.stack)
            || !sane(&[
                (d.poles as f64, 8., 32.),
                (d.turns as f64, 1., 60.),
                (d.strands as f64, 1., 15.),
                (d.sun as f64, 12., 48.),
                (d.planet as f64, 12., 80.),
                (d.planets as f64, 2., 6.),
                (d.lobes as f64, 4., 16.),
                (d.gap, 0.1, 3.),
                (d.wall, 1., 10.),
                (d.radius, 27., 80.),
                (d.module_mm, 0.5, 2.),
                (d.face, 5., 18.),
                (d.backlash, 0., 0.5),
                (d.eccentric, 0.1, 4.),
                (d.pin_circle, 55., 165.),
                (d.disc, 5., 15.),
                (d.relief, 0., 0.5),
            ])
        {
            return Err("Part dimensions are outside the supported editor ranges.".into());
        }
        if !sane(&[
            (c.volts, 6., 110.),
            (c.watts, 1., 20000.),
            (c.current, 0.1, 200.),
            (c.ambient, -30., 100.),
            (c.cooling, 1., 100.),
            (c.mount, 0., 20.),
            (c.initial, -30., 200.),
            (c.seconds, 0.01, 60.),
            (c.peak_rpm, 0., 10000.),
            (c.winding_limit, 50., 220.),
            (c.quantity as f64, 1., 100000.),
            (c.load_inertia, 0., 10.),
            (c.radial_load, 0., 1e5),
            (c.axial_load, 0., 1e5),
            (c.labor, 0., 2000.),
            (c.process_mm, 0.0001, 2.),
            (c.custom_factor, 0.01, 100.),
        ]) {
            return Err("Operating conditions outside supported range.".into());
        }
        if !sane(&[
            (b.width, 10., 180.),
            (b.length, 10., 180.),
            (b.height, 1., 60.),
            (b.pattern[0], 2., 170.),
            (b.pattern[1], 2., 170.),
            (b.connector, 0., 50.),
            (b.vmin, 0., 110.),
            (b.vmax, 1., 120.),
            (b.rms, 0.1, 180.),
            (b.pulse, 0.1, 250.),
            (b.pulse_time, 0.01, 60.),
            (b.power, 1., 20000.),
            (b.loss, 0., 0.5),
            (b.mass, 0.001, 1.),
            (b.price.unwrap_or(0.), 0., 10000.),
        ]) {
            return Err("Custom board fields outside supported range.".into());
        }
        let base = Catalog::default();
        if self.catalog.items.len() != base.items.len()
            || base.items.iter().any(|a| {
                self.catalog
                    .items
                    .iter()
                    .filter(|p| {
                        p.id == a.id
                            && p.mesh == a.mesh
                            && p.url.starts_with("https://")
                            && p.price.is_none_or(|v| (0.0..=1e6).contains(&v))
                    })
                    .count()
                    != 1
            })
        {
            return Err(
                "Missing, duplicate or incompatible catalog item. No part substitutions made."
                    .into(),
            );
        }
        Ok(())
    }
    pub const MAX_BYTES: usize = 4 * 1024 * 1024;
    pub fn check_size(bytes: u64) -> Result<(), String> {
        if bytes > Self::MAX_BYTES as u64 {
            return Err("Project exceeds the supported 4 MiB size.".into());
        }
        Ok(())
    }
    pub fn decode(data: &[u8]) -> Result<Self, String> {
        Self::check_size(data.len() as u64)?;
        let p: Self =
            serde_json::from_slice(data).map_err(|e| format!("Cannot open project · {e}"))?;
        p.validate()?;
        Ok(p)
    }
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        self.validate()?;
        let data = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        Self::check_size(data.len() as u64)?;
        Ok(data)
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load(path: &Path) -> Result<Self, String> {
        Self::check_size(fs::metadata(path).map_err(|e| e.to_string())?.len())?;
        Self::decode(&fs::read(path).map_err(|e| e.to_string())?)
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let data = self.encode()?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut f = fs::File::create_new(&tmp).map_err(|e| e.to_string())?;
        let result = (|| -> io::Result<()> {
            f.write_all(&data)?;
            f.sync_all()?;
            drop(f);
            fs::rename(&tmp, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result.map_err(|e| e.to_string())
    }
}
