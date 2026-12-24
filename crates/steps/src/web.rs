//! Browser glue. File contents stay local and use the same codec as desktop.
use crate::bench::{Bench, DialogKind};
use bevy::prelude::*;
use std::{path::PathBuf, pin::Pin};
use steps_core::Project;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen(module = "/src/browser.js")]
extern "C" {
    #[wasm_bindgen(catch)]
    fn download_project(name: &str, data: &[u8], rename: bool) -> Result<bool, JsValue>;
    fn page_state(dirty: bool);
}

pub fn download(name: &str, data: &[u8], rename: bool) -> Result<bool, String> {
    download_project(name, data, rename).map_err(|_| "Could not start download".to_string())
}

pub fn sync_page(b: Res<Bench>, mut last: Local<Option<bool>>) {
    if b.frames >= 4 && *last != Some(b.dirty) {
        page_state(b.dirty);
        *last = Some(b.dirty);
    }
}

type Selection = Option<(PathBuf, Result<Project, String>)>;
type Picker = Pin<Box<dyn Future<Output = Selection>>>;

#[derive(Default)]
pub struct ProjectDialog(Option<(u64, Picker)>);

async fn pick() -> Selection {
    let file = rfd::AsyncFileDialog::new()
        .set_title("Open a steps project")
        .add_filter("steps project", &["steps"])
        .pick_file()
        .await?;
    let selected = file.inner();
    let data = async {
        Project::check_size(selected.size() as u64)?;
        let buffer = JsFuture::from(selected.array_buffer())
            .await
            .map_err(|_| "Cannot read project".to_string())?;
        Project::decode(&js_sys::Uint8Array::new(&buffer).to_vec())
    }
    .await;
    Some((file.file_name().into(), data))
}

pub fn file_dialog(mut dialog: NonSendMut<ProjectDialog>, mut b: ResMut<Bench>) {
    if dialog.0.is_none()
        && let Some(DialogKind::Open) = b.dialog.take()
    {
        dialog.0 = Some((b.rev, Box::pin(pick())));
    }
    if let Some((rev, future)) = dialog.0.as_mut()
        && let Some(selection) = bevy::tasks::block_on(bevy::tasks::poll_once(future.as_mut()))
    {
        if let Some((name, result)) = selection {
            if b.rev == *rev {
                b.open_project(name, result);
            } else {
                b.status = "Project changed during file selection. Open again.".into();
            }
        }
        dialog.0 = None;
    }
}
