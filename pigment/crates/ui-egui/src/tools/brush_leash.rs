//! Pigment (B17): Preferences › Cursors › Brush Leash, the smoothing string's switch and colour
//! (Photoshop's "Show Leash While Smoothing"; the JavaScript Pigment's `cursors.leashColor`).
//!
//! The string is the framework's `StraightLinePreview`, whose colour is the theme's overlay ink with
//! no per-instance colour. In that colour it is drawn by the framework, as upstream draws it; in any
//! other it is drawn here the same way (a thick dark halo under a thin line, a dot at the brush end)
//! in the preference's colour. A colour on `StraightLinePreview` itself is a request for the
//! project's owner (`docs/FORK.md`).

use craft::behavior::kurbo::Point;
use craft::ui::canvas::canvas_space;
use craft::ui::canvas_controls::StraightLinePreview;
use craft::ui::contract::Show as _;
use craft::ui::primitives::StrokeWidth;
use craft::ui::runtime::env::Env;
use craft::ui::style::StyleCx;
use egui::{Color32, Stroke};

use crate::PhotocraftApp;

/// Below this length on screen (points) the framework's line draws nothing; the same here.
const MIN_LENGTH: f32 = 2.0;

/// How the leash shows, from the preferences and the theme's overlay ink.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    /// Show Leash While Smoothing is off.
    Hidden,
    /// The theme's own colour: the framework draws it.
    Theme,
    /// Drawn here in this colour.
    Own(Color32),
}

/// The look of the leash for `show` and the stored `color` (`#rrggbb`; anything else reads as the
/// theme's), where the theme's overlay ink is `theme`.
pub(crate) fn look(show: bool, color: &str, theme: Color32) -> Look {
    if !show {
        return Look::Hidden;
    }
    match photocraft_engine::prefs::parse_hex(color) {
        Some([r, g, b]) if Color32::from_rgb(r, g, b) != theme => Look::Own(Color32::from_rgb(r, g, b)),
        _ => Look::Theme,
    }
}

/// Shows the smoothing string from `brush_end` to `pointer_end` (document units) over the canvas
/// body `rect`, as Preferences › Cursors says.
pub(crate) fn show(ui: &mut egui::Ui, app: &PhotocraftApp, rect: egui::Rect, brush_end: Point, pointer_end: Point) {
    let env = Env::of(ui);
    let cx = StyleCx::of_env(ui.ctx(), &env);
    let (ink, halo) = (cx.color(cx.tokens.color.overlay.stroke).egui(), cx.color(cx.tokens.color.overlay.halo).egui());
    let ppp = ui.ctx().pixels_per_point();
    let (thin, thick) = (StrokeWidth::Thin.points(cx.tokens, ppp), StrokeWidth::Thick.points(cx.tokens, ppp));
    let cursors = &app.session.prefs().cursors;
    let look = look(cursors.show_brush_leash, &cursors.brush_leash_color, ink);
    match look {
        Look::Hidden => {}
        Look::Theme => {
            StraightLinePreview::new(tl!("Smoothing"), brush_end, pointer_end).dot().show_at(ui, rect);
        }
        Look::Own(color) => {
            let finite = [brush_end, pointer_end].iter().all(|p| p.x.is_finite() && p.y.is_finite());
            let Some(space) = canvas_space(&env.view()).filter(|_| finite) else { return };
            let (a, b) = (space.view.to_screen(brush_end), space.view.to_screen(pointer_end));
            if a.distance(b) < MIN_LENGTH {
                return;
            }
            let painter = ui.painter_at(rect);
            painter.line_segment([a, b], Stroke::new(thick, halo));
            painter.line_segment([a, b], Stroke::new(thin, color));
            painter.circle_filled(a, cx.tokens.stroke.thick, color);
        }
    }
    #[cfg(test)]
    SHOWN.with(|s| s.set(Some(look)));
}

#[cfg(test)]
thread_local! {
    /// What the last [`show`] on this thread drew (tests: the canvas pass runs on the test's thread).
    pub(crate) static SHOWN: std::cell::Cell<Option<Look>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
#[path = "brush_leash_tests.rs"]
mod tests;
