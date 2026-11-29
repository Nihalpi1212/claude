//! Pigment: the Shake Reduction dialog's rows (PORTS-B row 28, package B13).
//!
//! The dialog is the generic filter dialog of `filter.sharpen.shakeReduction`'s notation. This module
//! gives its rows Photoshop's labels and adds the Blur Trace row: the trace the filter would estimate
//! (a small image of the kernel, its length and angle), estimated by `photocraft_algo::shake` on the
//! selection, or the canvas, grown by the Blur Trace Bounds, as the filter does. The estimate runs
//! in the dialog's pass, so it is kept in the context's memory by document, revision, layer and
//! bounds, and runs again only when one of them changes.

use craft::ui::contract::Show as _;
use craft::ui::display::{Shade, Text};
use craft::ui::patterns::form_dialogs::{DialogFields, Param, ParamKind};
use craft::ui::primitives::textures::TextureCache;
use craft::ui::runtime::env::{Label, UnitKind};
use craft::ui::style::TypeRole;
use egui::{Color32, ColorImage, TextureOptions, pos2, vec2};
use photocraft_algo::shake::{self, ShakeKernel};
use photocraft_geom::Rect;
use photocraft_raster::Surface;

use crate::PhotocraftApp;
use crate::theme::Tokens;

pub(crate) const COMMAND: &str = photocraft_engine::commands::shake_cmds::ID;
/// The key of the Blur Trace row (a custom row: it writes no field).
const TRACE: &str = "blurTrace";
/// The side of the trace image, in points.
const SIDE: f32 = 96.0;

/// What the estimate depends on besides the bounds: document, revision, layer.
type Source = (u64, u64, u64);

/// The cached estimate: its source, the bounds' bits and the trace found (or none).
#[derive(Clone)]
struct Cached {
    key: (Source, u32),
    trace: Option<ShakeKernel>,
}

/// Photoshop's labels on the notation's rows, Blur Trace Bounds in pixels, and the Blur Trace row last.
pub(crate) fn rows(app: &mut PhotocraftApp, params: &mut Vec<Param>) {
    for p in params.iter_mut() {
        match p.key.as_str() {
            "traceBounds" => {
                p.label = Label::from(tl!("Blur Trace Bounds"));
                *p = p.clone().unit(UnitKind::Pixels);
            }
            "sourceNoise" => {
                if let ParamKind::Choice { options, .. } = &mut p.kind {
                    for (id, label) in options.iter_mut() {
                        *label = Label::from(match id.as_str() {
                            "auto" => tl!("Auto").to_string(),
                            "low" => tl!("Low").to_string(),
                            "medium" => tl!("Medium").to_string(),
                            "high" => tl!("High").to_string(),
                            other => other.to_owned(),
                        });
                    }
                }
            }
            _ => {}
        }
    }
    if let Some(source) = source(app) {
        params.push(trace_row(source));
    }
}

/// The layer the filter would run on, its key, the area it estimates around and the edge it stops at.
struct Target {
    key: Source,
    surface: Surface,
    area: Rect,
    domain: Rect,
}

fn source(app: &mut PhotocraftApp) -> Option<Target> {
    let (layer, surface, _) = crate::dialogs::distort_ui::active_filter_target(app).ok()?;
    let st = app.session.active()?;
    let (doc, canvas, revision, selection) = (st.doc.id.0, st.doc.bounds(), st.revision, st.doc.selection.clone());
    let area = selection.map(|s| app.cached_bounds(u64::MAX - doc, &s)).filter(|b| !b.is_empty()).unwrap_or(canvas);
    let domain = canvas.union(&surface.content_bounds());
    Some(Target { key: (doc, revision, layer.0), surface, area, domain })
}

/// The search rectangle of `bounds` px around `area`, inside `domain` (the filter's).
pub(crate) fn search_rect(area: Rect, domain: Rect, bounds: f32) -> Rect {
    area.intersect(&domain).inflate(shake::trace_bounds(bounds).ceil() as i32).intersect(&domain)
}

/// Where the context's memory keeps the last estimate.
fn cache_id() -> egui::Id {
    egui::Id::unique("pigment-shake-trace")
}

/// The trace for `bounds` px: from the context's memory, or estimated now.
fn trace(ctx: &egui::Context, t: &Target, bounds: f32) -> Option<ShakeKernel> {
    let id = cache_id();
    let key = (t.key, shake::trace_bounds(bounds).to_bits());
    if let Some(c) = ctx.data(|d| d.get_temp::<Cached>(id)).filter(|c| c.key == key) {
        return c.trace;
    }
    let found = shake::estimate_kernel(&t.surface, search_rect(t.area, t.domain, bounds), bounds);
    ctx.data_mut(|d| d.insert_temp(id, Cached { key, trace: found.clone() }));
    found
}

/// The kernel as a grey image, its peak white.
pub(crate) fn kernel_image(k: &ShakeKernel) -> ColorImage {
    let peak = k.data.iter().copied().fold(0.0f32, f32::max).max(1e-12);
    let pixels = k.data.iter().map(|v| Color32::from_gray((v / peak * 255.0).round().clamp(0.0, 255.0) as u8)).collect();
    ColorImage::new([k.size, k.size], pixels)
}

/// What the row says under the image.
pub(crate) fn caption(trace: Option<&ShakeKernel>) -> String {
    match trace {
        Some(k) => crate::i18n::fmt(tl!("{length} px at {angle}°"), &[("length", &format!("{:.1}", k.length)), ("angle", &format!("{:.0}", k.angle))]),
        None => tl!("No blur trace found: the filter leaves the image as it is").to_string(),
    }
}

fn trace_row(t: Target) -> Param {
    Param::custom(TRACE, tl!("Blur Trace"), move |ui, fields: &mut DialogFields, _| {
        let bounds = fields.number("traceBounds").filter(|v| v.is_finite()).unwrap_or(41.0) as f32;
        let found = trace(ui.ctx(), &t, bounds);
        let tokens = Tokens::get(ui.ctx());
        ui.vertical(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(SIDE, SIDE), egui::Sense::hover());
            ui.painter().rect_filled(r, tokens.radius_sm, Color32::BLACK);
            if let Some(k) = &found {
                let texture = TextureCache::texture_with(
                    ui.ctx(),
                    ("pigment-shake-trace", k.size, k.length.to_bits(), k.angle.to_bits()),
                    TextureOptions::NEAREST,
                    || kernel_image(k),
                );
                let uv = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                ui.painter().image(texture, r.shrink(4.0), uv, Color32::WHITE);
            }
            Text::new(caption(found.as_ref())).role(TypeRole::Label).shade(Shade::Muted).show(ui);
        })
        .response
    })
}

#[cfg(test)]
mod tests;
