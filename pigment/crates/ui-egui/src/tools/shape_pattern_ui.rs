//! Pigment (B15): the Pattern tab of the shape Fill and Stroke chips (Photoshop's shape Fill and Stroke popover), in
//! the options bar and in the Shape Properties panel alike.
//!
//! The tab is the framework's: [`PaintChip::pattern_editor`] with craft-draw's [`PatternFillEditor`] (the pattern
//! grid, Snap to Origin, Angle, Scale and Link with Layer) as its body, over the session's patterns and the active
//! document's own. A pattern picked or edited there is a [`PaintChange::Pattern`]: `shape.edit` (or the next shape's
//! `shape.create`) with the pattern object form, which copies a library pattern into the document.

use std::sync::Arc;

use craft::color_ui::ui::{ImagePreview, Paint, PaintChip};
use craft::draw::ui::pattern::{PatternFillEditor, PatternFillOptions, PatternSwatch};
use craft::draw::ui::shape::ShapeAppearance;
use craft::ui::contract::{Bind, Show as _};
use craft::ui::primitives::textures::{CachedTexture, Revision, TextureStore, TextureStoreOptions};
use photocraft_doc::{Fill, Pattern};
use serde_json::{Value, json};

use craft::behavior::IconId;
use craft::ui::buttons::IconButton;
use craft::ui::choice::Checkbox;
use craft::ui::contract::{PopupKind, Props as _, ShowContainer as _, clicked};
use craft::ui::display::Divider;
use craft::ui::layout_components::Row;
use craft::ui::popover::Popover;
use craft::ui::runtime::env::Label;

use crate::PhotocraftApp;
use crate::state::Tool;

/// A pattern the chips offer: its id, its stored name, the name shown and its tile.
struct Choice {
    id: String,
    name: String,
    shown: String,
    texture: CachedTexture,
}

/// The patterns the Fill and Stroke chips offer, with what their Pattern tabs produced this pass.
pub(crate) struct PatternChoices {
    choices: Vec<Choice>,
    swatches: Vec<PatternSwatch>,
    /// What a switch to the Pattern tab sets: the Patterns panel's pattern (Photoshop's default), else the first.
    default: Option<Fill>,
    /// The patterns the chips' editors produced this pass, fill then stroke.
    pub(crate) edited: [Option<Fill>; 2],
}

/// The 64-px swatch of `p`, kept by the framework's texture store under its id.
fn texture(ctx: &egui::Context, p: &Pattern) -> CachedTexture {
    let store = TextureStore::<String>::in_context(ctx, "pigment-shape-patterns", TextureStoreOptions::thumbnails());
    store.get_or_put(ctx, p.id.clone(), Revision::of(&(p.width, p.height, &p.name)), || crate::panels::preset_browser::pattern_image(p))
}

/// Pigment (BR2-H4): the options bar's tool default `paint` as the next shape (or a Fill-on or new stroke) takes it. A
/// pattern that neither the library nor the active document holds (a document's pattern picked in another document,
/// or remembered across a restart) gives way to the colour (`None`), so the Shape tools still draw.
pub(crate) fn usable_tool_paint<'a>(session: &photocraft_engine::Session, paint: Option<&'a Fill>) -> Option<&'a Fill> {
    paint.filter(|f| match f {
        Fill::Pattern { id, name, .. } => [id, name].into_iter().any(|k| !k.is_empty() && photocraft_engine::pattern_cmds::resolve_id(session, k).is_some()),
        _ => true,
    })
}

impl PatternChoices {
    /// The library's patterns, then the active document's that the library lacks (a pattern a PSD brought in).
    pub(crate) fn of(session: &photocraft_engine::Session, ctx: &egui::Context) -> PatternChoices {
        let doc = session.active().map(|st| st.doc.patterns.as_slice()).unwrap_or_default();
        let mut choices: Vec<Choice> = Vec::new();
        for p in session.patterns.items.iter().chain(doc) {
            if !p.is_paintable() || choices.iter().any(|c| c.id == p.id) {
                continue;
            }
            choices.push(Choice { id: p.id.clone(), name: p.name.clone(), shown: p.display_name().to_string(), texture: texture(ctx, p) });
        }
        let swatches = choices.iter().map(|c| PatternSwatch::new(c.id.clone(), c.shown.clone())).collect();
        let first = photocraft_engine::pattern_cmds::resolve_id(session, "").filter(|id| choices.iter().any(|c| c.id == *id));
        let default = first.or_else(|| choices.first().map(|c| c.id.clone())).and_then(|id| {
            let c = choices.iter().find(|c| c.id == id)?;
            Some(Fill::Pattern { name: c.name.clone(), scale: 1.0, id: c.id.clone(), angle: 0.0, link: true, phase: (0.0, 0.0) })
        });
        PatternChoices { choices, swatches, default, edited: [None, None] }
    }

    fn find(&self, id: &str, name: &str) -> Option<&Choice> {
        self.choices.iter().find(|c| !id.is_empty() && c.id == id).or_else(|| self.choices.iter().find(|c| c.name == name))
    }

    /// The chip's preview of a pattern fill: its tile and its name.
    pub(crate) fn preview(&self, f: &Fill) -> ImagePreview {
        let Fill::Pattern { name, id, .. } = f else { return ImagePreview::default() };
        match self.find(id, name) {
            Some(c) => ImagePreview::new(c.shown.clone(), Some(c.texture)),
            None => ImagePreview::new(name.clone(), None),
        }
    }

    /// The preview a switch to the Pattern tab shows; `None` without patterns (no Pattern tab).
    pub(crate) fn default_preview(&self) -> Option<ImagePreview> {
        self.default.as_ref().map(|f| self.preview(f))
    }

    /// The pattern chip `slot` (0 the fill, 1 the stroke) stands for: what its editor produced this pass, else its own
    /// pattern (`current`), else the default.
    pub(crate) fn pattern(&self, slot: usize, current: Option<&Fill>) -> Option<Fill> {
        self.edited.get(slot).cloned().flatten().or_else(|| current.filter(|f| matches!(f, Fill::Pattern { .. })).cloned()).or_else(|| self.default.clone())
    }

    /// The chips' paints with each pattern's tile, so the chip draws it ([`paint_of`](crate::shape_paint_ui::paint_of)
    /// names a pattern without one).
    pub(crate) fn decorate(&self, appearance: &mut ShapeAppearance, fill: Option<&Fill>, stroke: Option<&Fill>) {
        for (paint, f) in [(&mut appearance.fill, fill), (&mut appearance.stroke, stroke)] {
            if let (Paint::Pattern(_), Some(f @ Fill::Pattern { .. })) = (&*paint, f) {
                *paint = Paint::Pattern(self.preview(f));
            }
        }
    }

    /// The pattern fill `options` stand for.
    fn fill_of(&self, options: &PatternFillOptions) -> Option<Fill> {
        let c = self.find(&options.pattern, "")?;
        let finite = |v: f64, fallback: f64| if v.is_finite() { v } else { fallback };
        Some(Fill::Pattern {
            name: c.name.clone(),
            scale: (finite(options.scale, 100.0).clamp(1.0, 1000.0) / 100.0) as f32,
            id: c.id.clone(),
            angle: finite(options.angle, 0.0).clamp(-180.0, 180.0) as f32,
            link: options.link,
            phase: (finite(options.phase[0], 0.0) as f32, finite(options.phase[1], 0.0) as f32),
        })
    }
}

/// The options the Pattern tab's editor shows for `f`.
fn options_of(f: &Fill) -> Option<PatternFillOptions> {
    let Fill::Pattern { id, scale, angle, link, phase, .. } = f else { return None };
    let mut o = PatternFillOptions::bitmap(id.clone());
    o.scale = f64::from(*scale) * 100.0;
    o.angle = f64::from(*angle);
    o.link = *link;
    o.phase = [f64::from(phase.0), f64::from(phase.1)];
    Some(o)
}

/// `chip` with the Pattern tab: `from` is the pattern the chip stands for ([`PatternChoices::pattern`]). Without
/// patterns there is no tab.
pub(crate) fn pattern_tab<'c>(chip: PaintChip<'c>, slot: usize, choices: &'c mut PatternChoices, from: Option<Fill>) -> PaintChip<'c> {
    let Some(default) = choices.default_preview() else { return chip };
    let tiles: Arc<Vec<(String, egui::TextureId)>> = Arc::new(choices.choices.iter().map(|c| (c.id.clone(), c.texture.id)).collect());
    chip.pattern_editor(default, move |ui: &mut egui::Ui| {
        // A second run in the same pass starts from what the first produced.
        let base = choices.edited[slot].clone().or_else(|| from.clone())?;
        let before = options_of(&base)?;
        let mut options = before.clone();
        let tiles = Arc::clone(&tiles);
        PatternFillEditor::new(tl!("Pattern").to_owned(), Bind::bound(&mut options), &choices.swatches)
            .thumbnails(move |cx, rect, swatch| {
                if let Some((_, texture)) = tiles.iter().find(|(id, _)| *id == swatch.id) {
                    cx.picture(*texture, rect, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)), 0.0);
                }
            })
            .show(ui);
        if options == before {
            return None;
        }
        let fill = choices.fill_of(&options)?;
        let preview = choices.preview(&fill);
        choices.edited[slot] = Some(fill);
        Some(preview)
    })
}

/// The pattern paint `f` as `shape.create` and `shape.edit` take it (the object form).
pub(crate) fn pattern_param(f: &Fill) -> Value {
    match f {
        Fill::Pattern { name, scale, id, angle, link, phase } => json!({"pattern": {
            "id": id, "name": name, "scale": f64::from(*scale) * 100.0, "angle": angle, "link": link, "phase": [phase.0, phase.1],
        }}),
        _ => Value::Null,
    }
}

/// `shape.create` geometry `p` with the gear's smoothing: `smoothCorners`, and for a star `smoothIndents`, each
/// only when on (so a plain polygon's params stay upstream's).
pub(crate) fn smooth_params(p: &mut Value, o: &crate::state::ToolOptions, star: bool) {
    if o.polygon_smooth_corners {
        p["smoothCorners"] = json!(true);
    }
    if star && o.polygon_smooth_indents {
        p["smoothIndents"] = json!(true);
    }
}

/// Whether the gear's popover is open, kept by the framework per viewer.
#[derive(Clone, Copy, Default)]
struct GearOpen(bool);

/// What the gear edits: the selected polygon shape layer (from Path or Direct Selection), else the next shape.
enum GearTarget {
    Layer { layer: photocraft_doc::LayerId, corners: bool, indents: bool, star: bool },
    Tool { star: bool },
}

fn gear_target(tool: Tool, target: Option<(photocraft_doc::LayerId, Option<&photocraft_doc::LiveShape>)>) -> Option<GearTarget> {
    match (tool, target) {
        (Tool::Polygon, _) => Some(GearTarget::Tool { star: false }),
        (Tool::Star, _) => Some(GearTarget::Tool { star: true }),
        (
            Tool::PathSelection | Tool::DirectSelection,
            Some((layer, Some(photocraft_doc::LiveShape::Polygon { star_ratio, smooth_corners, smooth_indents, .. }))),
        ) => Some(GearTarget::Layer { layer, corners: *smooth_corners, indents: *smooth_indents, star: *star_ratio > 0.0 && *star_ratio < 1.0 }),
        _ => None,
    }
}

/// The Polygon and Star tools' gear (Photoshop's Polygon tool options): Smooth Corners and Smooth Star Indents, the
/// latter for a star only. With a polygon shape layer selected from Path or Direct Selection the gear edits it (one
/// `shape.edit` step); with the Polygon or Star tool it sets the next shape's, which the drag and Create Polygon both
/// take. Photoshop's Create Polygon dialog and Shape Properties have the boxes too; those are the framework's and take
/// no new fields (FORK.md).
pub(crate) fn polygon_gear(
    app: &mut PhotocraftApp,
    ui: &mut egui::Ui,
    tool: Tool,
    target: Option<(photocraft_doc::LayerId, Option<&photocraft_doc::LiveShape>)>,
) {
    let Some(target) = gear_target(tool, target) else { return };
    let (corners, indents, star) = match &target {
        GearTarget::Layer { corners, indents, star, .. } => (*corners, *indents, *star),
        GearTarget::Tool { star } => (app.ui.tool_options.polygon_smooth_corners, app.ui.tool_options.polygon_smooth_indents, *star),
    };
    let mut next: (Option<bool>, Option<bool>) = (None, None);
    Divider::vertical().show(ui);
    Row::new().show(ui, |ui, cx| {
        let open = &mut cx.memory.shown::<GearOpen>(cx.id).0;
        let words = tl!("Polygon options").to_owned();
        let gear = IconButton::new(IconId::new("settings"))
            .label(Label::from(words.clone()))
            .tooltip(Label::from(words.clone()))
            .popup(PopupKind::Dialog)
            .expanded(*open)
            .show(ui)
            .response;
        if clicked(&gear) {
            *open = !*open;
        }
        Popover::new(Label::from(words), Bind::bound(open)).opened_by(&gear).show(ui, |ui, _| {
            next.0 = Checkbox::new(Bind::given(corners)).label(tl!("Smooth Corners").to_owned()).show(ui).value().copied();
            next.1 = Checkbox::new(Bind::given(indents && star)).label(tl!("Smooth Star Indents").to_owned()).enabled(star).show(ui).value().copied();
        });
    });
    let (corners_now, indents_now) = (next.0.filter(|v| *v != corners), next.1.filter(|v| *v != indents && star));
    if corners_now.is_none() && indents_now.is_none() {
        return;
    }
    match target {
        GearTarget::Tool { .. } => {
            let o = &mut app.ui.tool_options;
            if let Some(v) = corners_now {
                o.polygon_smooth_corners = v;
            }
            if let Some(v) = indents_now {
                o.polygon_smooth_indents = v;
            }
        }
        GearTarget::Layer { layer, .. } => {
            let mut p = json!({"layer": layer.0});
            if let Some(v) = corners_now {
                p["smoothCorners"] = json!(v);
            }
            if let Some(v) = indents_now {
                p["smoothIndents"] = json!(v);
            }
            if let Err(e) = app.run("shape.edit", p) {
                app.ui.status = e;
                app.ui.status_error = true;
            }
        }
    }
}

#[cfg(test)]
#[path = "shape_pattern_ui_tests.rs"]
mod tests;
