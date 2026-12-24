mod bench;
mod bom;
mod drawing;
mod inspector;
mod mesh;
mod plots;
mod scene;
mod style;
mod ui;
use bench::*;
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
#[cfg(target_arch = "wasm32")]
mod web;
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};
#[cfg(target_arch = "wasm32")]
use web::{ProjectDialog, file_dialog};
#[cfg(not(target_arch = "wasm32"))]
fn startup() -> (Bench, Window) {
    let mut state = Bench::default();
    if let Some(path) = std::env::args_os().nth(1) {
        state.open_path(path.into());
    }
    let size = std::env::var("STEPS_WINDOW")
        .ok()
        .and_then(|s| {
            let (x, y) = s.split_once('x')?;
            Some((
                x.parse::<u32>().ok()?.clamp(480, 4096),
                y.parse::<u32>().ok()?.clamp(660, 2304),
            ))
        })
        .unwrap_or((1360, 852));
    (
        state,
        Window {
            resolution: size.into(),
            resize_constraints: bevy::window::WindowResizeConstraints {
                min_width: 480.,
                min_height: 660.,
                ..default()
            },
            ..default()
        },
    )
}

#[cfg(target_arch = "wasm32")]
fn startup() -> (Bench, Window) {
    (
        Bench::default(),
        Window {
            canvas: Some("#steps".into()),
            fit_canvas_to_parent: true,
            ..default()
        },
    )
}

fn main() {
    let (state, window) = startup();
    App::new()
        .insert_resource(state)
        .insert_non_send(ProjectDialog::default())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            close_when_requested: false,
            primary_window: Some(Window {
                title: "steps    /    QDD Studio".into(),
                ..window
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin::default())
        .add_systems(Startup, (mesh::load_stock, scene::studio))
        .add_systems(
            Update,
            (
                close_project,
                file_dialog,
                tick,
                scene::pick,
                scene::regenerate,
                scene::sync,
                scene::section_meshes,
                scene::camera,
                #[cfg(not(target_arch = "wasm32"))]
                capture,
                #[cfg(target_arch = "wasm32")]
                web::sync_page,
            )
                .chain(),
        )
        .add_systems(EguiPrimaryContextPass, ui::interface)
        .run();
}
fn close_project(
    mut b: ResMut<Bench>,
    mut close: MessageReader<bevy::window::WindowCloseRequested>,
    mut exit: MessageWriter<AppExit>,
) {
    if close.read().count() > 0 {
        b.file(FileAction::Quit, false)
    }
    if b.exiting {
        exit.write(AppExit::Success);
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn capture(mut cmds: Commands, keys: Res<ButtonInput<KeyCode>>, b: Res<Bench>) {
    if keys.just_pressed(KeyCode::F8)
        || (b.frames == 60 && std::env::var_os("STEPS_CAPTURE").is_some())
    {
        let name = std::env::var_os("STEPS_CAPTURE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis();
                let name = format!(
                    "steps-{}-{:?}-{:?}-{stamp}.png",
                    b.p.design.family.name(),
                    b.view,
                    b.tab
                );
                info!("Capturing {name} in temporary folder");
                std::env::temp_dir().join(name)
            });
        cmds.spawn(Screenshot::primary_window())
            .observe(save_to_disk(name));
    }
}
