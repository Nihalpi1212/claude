//! Pigment: Filter › Lens Correction… as a workspace (PORTS-B rows 25–27, REBASE-BR1 "B12"), in place of the
//! generic parameter dialog: Pigment's own [`LensCorrectionWorkspace`] on the app's dialog host. This module is the
//! app's side of it, after `wide_angle_ui.rs`: the layer's proxy (≤ 800 px), the preview job that corrects it with
//! the workspace's fields, the grid remembered in `Preferences.dialogs["lensCorrection"]`, the Grid Color picker,
//! and what OK runs: `filter.lensCorrection` with the fields, one history step.
//!
//! The menu (and ⇧⌘R) opens the workspace when the command comes with no params; with params (scripts, MCP, Actions)
//! the command runs as before, with no dialog. Automation drives the open workspace through
//! `control::dialogs::workspace_ui`.

mod tools;
mod workspace;

#[cfg(test)]
mod tests;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use craft::imaging::ui::wide_angle::PreviewDone;
use craft::ui::canvas::RasterSource;
use craft::ui::dialog::{DialogId, DialogResult, HostedWorkspace};
use craft::ui::runtime::pending::Job;
use photocraft_algo::exif::CameraInfo;
use photocraft_doc::{DocId, LayerId};
use photocraft_engine::lens_cmds::{LENS as KEY, lens_params};
use photocraft_geom::Rect;
use photocraft_raster::Surface;
use serde_json::{Value, json};

use crate::PhotocraftApp;
use crate::gallery_ui::SharedPicture;
pub(crate) use workspace::{GridPrefs, LensCorrectionWorkspace, LensFields};

const PROXY_SIDE: usize = 800;
/// Where the grid is kept between opens and launches (`prefs.dialogs`).
pub(crate) const PREFS_KEY: &str = "lensCorrection";

/// The hosted Lens Correction workspace.
pub(crate) type Hosted = HostedWorkspace<LensCorrectionWorkspace>;

/// The layer as the workspace shows it: the proxy, the corrected picture the preview job writes.
pub(crate) struct PcLensSource {
    proxy: Arc<Surface>,
    /// The proxy's rect (from the origin) and document pixels per proxy pixel.
    pf: Rect,
    target: Value,
    info: Option<CameraInfo>,
    original: SharedPicture,
    corrected: SharedPicture,
    ready: Arc<AtomicBool>,
}

impl PcLensSource {
    fn new(proxy: Surface, size: (usize, usize), target: Value, info: Option<CameraInfo>) -> Self {
        let (pw, ph) = size;
        let picture_size = craft::behavior::PixelSize::new(pw as u32, ph as u32);
        let original = SharedPicture::new(picture_size);
        original.replace(crate::gallery_ui::image(&proxy, pw, ph), 1, [0, 0]);
        PcLensSource {
            proxy: Arc::new(proxy),
            pf: Rect::new(0, 0, pw as i32, ph as i32),
            target,
            info,
            original,
            corrected: SharedPicture::new(picture_size),
            ready: Arc::new(AtomicBool::new(false)),
        }
    }

    /// The layer as it is.
    pub(crate) fn original(&self) -> &dyn RasterSource {
        &self.original
    }

    /// The last ready corrected preview.
    pub(crate) fn corrected(&self) -> Option<&dyn RasterSource> {
        self.ready.load(Ordering::Acquire).then_some(&self.corrected as &dyn RasterSource)
    }

    /// The job that corrects the proxy with `params` (the workspace's fields) and writes the corrected picture.
    pub(crate) fn preview_job(&self, params: &Value) -> workspace::PreviewJob {
        let state = self.state();
        let params = params.clone();
        Job::new(move |_progress, _cancel| state.run(&params))
    }

    fn state(&self) -> PreviewState {
        PreviewState {
            proxy: self.proxy.clone(),
            pf: self.pf,
            target: self.target.clone(),
            info: self.info.clone(),
            picture: self.corrected.clone(),
            ready: self.ready.clone(),
        }
    }
}

/// What the preview job needs of the source.
#[derive(Clone)]
struct PreviewState {
    proxy: Arc<Surface>,
    pf: Rect,
    target: Value,
    info: Option<CameraInfo>,
    picture: SharedPicture,
    ready: Arc<AtomicBool>,
}

impl PreviewState {
    fn run(&self, params: &Value) -> Result<PreviewDone, String> {
        let t0 = crate::gpu_canvas::now_ms();
        let out = preview_surface(&self.proxy, self.pf, &self.target, self.info.as_ref(), params)?;
        self.picture.replace(crate::gallery_ui::image(&out, self.pf.width() as usize, self.pf.height() as usize), 1, [0, 0]);
        self.ready.store(true, Ordering::Release);
        Ok(PreviewDone::new(Duration::from_secs_f64(((crate::gpu_canvas::now_ms() - t0) / 1000.0).max(0.0))))
    }
}

/// The corrected proxy for `params`. The distortion, fringe and perspective terms are relative to the frame, so the
/// proxy shows the geometry OK applies to the layer.
fn preview_surface(proxy: &Surface, pf: Rect, target: &Value, info: Option<&CameraInfo>, params: &Value) -> Result<Surface, String> {
    let lc = lens_params(KEY, params, pf, info).map_err(|e| e.to_string())?;
    let mut out = photocraft_algo::lens::correct(proxy, pf, &lc);
    if out.format() == proxy.format()
        && let Some(colors) =
            photocraft_engine::color_channels::explicit(&json!({"target": target}), proxy.format().mode.color_channels()).map_err(|e| e.to_string())?
    {
        photocraft_engine::color_channels::restrict_surface_in(proxy, &mut out, colors, pf).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// What the app keeps of the open workspace.
pub(crate) struct LensApp {
    id: DialogId,
    document: DocId,
    layer: LayerId,
    target: Value,
    /// The workspace's grid, saved with the preferences when it closes.
    grid: Arc<Mutex<GridPrefs>>,
    #[cfg(test)]
    source: Arc<PcLensSource>,
}

/// The grid the workspace opens with: the remembered one, else the JavaScript Pigment's defaults.
pub(crate) fn remembered_grid(app: &PhotocraftApp) -> GridPrefs {
    app.session
        .prefs()
        .dialogs
        .get(PREFS_KEY)
        .and_then(|v| serde_json::from_value::<GridPrefs>(v.clone()).ok())
        .unwrap_or_default()
        .sanitized()
}

fn persist_grid(app: &mut PhotocraftApp, grid: &GridPrefs) {
    if let Ok(value) = serde_json::to_value(grid) {
        app.session.prefs.edit(|p| {
            p.dialogs.insert(PREFS_KEY.into(), value);
        });
    }
}

/// The open workspace's fields for automation, with the layer it edits.
pub(crate) fn describe(app: &PhotocraftApp) -> Option<Value> {
    let w = app.lens_correction.as_ref()?;
    let mut v: Value = crate::distort_ui::workspace_fields(app, KEY).unwrap_or_else(|| json!({}));
    if let Some(o) = v.as_object_mut() {
        o.insert("document".into(), json!(w.document.0));
        o.insert("layer".into(), json!(w.layer.0));
    }
    Some(v)
}

/// Answers the workspace's colour requests, and runs OK's fields as `filter.lensCorrection` when it finished; on any
/// close the grid is saved.
pub(crate) fn take(app: &mut PhotocraftApp, _ctx: &egui::Context) {
    let Some(id) = app.lens_correction.as_ref().map(|w| w.id) else { return };
    let events = app.framework.dialogs.get_mut_by_id::<Hosted>(id).map(Hosted::take_events).unwrap_or_default();
    for event in events {
        let workspace::LensEvent::PickColor(request) = event;
        crate::color_picker_ui::open_for_request(app, id, request);
    }
    while let Some((key, color)) = crate::color_picker_ui::answer_for(app, id) {
        if key == workspace::GRID_COLOR
            && let Some(hosted) = app.framework.dialogs.get_mut_by_id::<Hosted>(id)
        {
            hosted.workspace_mut().set_grid_color(color);
        }
    }
    let Some(result) = app.framework.dialogs.take_by_id::<Hosted>(id) else { return };
    let Some(w) = app.lens_correction.take() else { return };
    let grid = w.grid.lock().map(|g| g.clone()).unwrap_or_default();
    persist_grid(app, &grid);
    let DialogResult::Ok(mut params) = result else { return };
    params["layer"] = json!(w.layer.0);
    if let Err(e) = app.run(KEY, crate::distort_ui::with_filter_target(params, &w.target)) {
        app.ui.status = e;
        app.ui.status_error = true;
    }
}

pub fn open(app: &mut PhotocraftApp, _ctx: &egui::Context) -> Result<(), String> {
    photocraft_engine::commands::find(KEY).map(|c| (c.enabled)(&app.session)).unwrap_or(Err("unknown command".into()))?;
    let (layer, surf, _) = crate::distort_ui::active_filter_target(app)?;
    let st = app.session.active().ok_or("no document")?;
    let frame = st.doc.bounds();
    let document = st.doc.id;
    let name = st.doc.layer(layer).map(|l| l.name.clone()).unwrap_or_default();
    let (w, h) = (frame.width() as usize, frame.height() as usize);
    let k = w.max(h).div_ceil(PROXY_SIDE).max(1);
    let (pw, ph) = (w.div_ceil(k).max(1), h.div_ceil(k).max(1));
    let proxy = if k == 1 {
        surf.clone()
    } else {
        photocraft_algo::resample::resize_surface(&surf, 1.0 / k as f64, 1.0 / k as f64, photocraft_algo::resample::Resample::Bilinear)
    };
    // The proxy starts at the origin.
    let mut px = Surface::new(surf.format());
    let (x0, y0) = ((frame.x0 as f64 / k as f64) as i32, (frame.y0 as f64 / k as f64) as i32);
    px.write_region(Rect::new(0, 0, pw as i32, ph as i32), &proxy.read_region(Rect::new(x0, y0, x0 + pw as i32, y0 + ph as i32)));
    let info = st.doc.metadata.exif.as_ref().map(|e| photocraft_algo::exif::read(e));
    let target = crate::distort_ui::colour_set_target(app);
    let source = Arc::new(PcLensSource::new(px, (pw, ph), target.clone(), info));
    let grid = Arc::new(Mutex::new(GridPrefs::default()));
    let workspace = LensCorrectionWorkspace::new(name, [w as u32, h as u32], LensFields::default(), remembered_grid(app), grid.clone());
    let id = app.framework.dialogs.open(HostedWorkspace::new(workspace, source.clone()));
    app.lens_correction = Some(LensApp {
        id,
        document,
        layer,
        target,
        grid,
        #[cfg(test)]
        source,
    });
    Ok(())
}

/// Opens the workspace for the menu command (no params); a `{ui}` request addresses the open workspace; any other
/// params run the command as before.
pub fn menu(app: &mut PhotocraftApp, ctx: &egui::Context, id: &str, params: &Value) -> Option<Result<Value, String>> {
    if id != KEY {
        return None;
    }
    if let Some(ui) = params.get("ui") {
        #[cfg(not(target_arch = "wasm32"))]
        return Some(if app.lens_correction.is_some() {
            crate::control::dialogs::workspace_ui(app, ctx, KEY, ui)
        } else {
            Err("Lens Correction is not open".into())
        });
        #[cfg(target_arch = "wasm32")]
        {
            let _ = ui;
            return Some(Err("Workspace controls are unavailable in the browser".into()));
        }
    }
    if params.as_object().is_none_or(|o| o.is_empty()) {
        return Some(open(app, ctx).map(|_| describe(app).unwrap_or(Value::Null)));
    }
    None
}
