//! Pigment (B16): Object Selection's Mode in the options bar, Rectangle or Lasso (PORTS-B row 34).

use craft::ui::contract::{Bind, Entry, Props as _, Show as _, ShowContainer as _, SideLabel, Sizing};
use craft::ui::form::Field;
use craft::ui::pickers::Select;

use crate::PhotocraftApp;
use crate::state::ObjectMode;

/// The Mode menu, after the operation buttons.
pub(super) fn mode(ui: &mut egui::Ui, app: &mut PhotocraftApp) {
    let entries = [Entry::new(ObjectMode::Rectangle, tl!("Rectangle")), Entry::new(ObjectMode::Lasso, tl!("Lasso"))];
    let o = &mut app.ui.tool_options;
    Field::new(tl!("Mode")).side(SideLabel::new().scrub(true)).sizing(Sizing::Content).show(ui, |ui, _| {
        Select::new(tl!("Mode"), Bind::bound(&mut o.object_mode), &entries).show(ui);
    });
}

/// The bar's hint for `mode`.
pub(super) fn hint(mode: ObjectMode) -> &'static str {
    match mode {
        ObjectMode::Rectangle => tl!("Drag a rectangle around the object"),
        ObjectMode::Lasso => tl!("Draw a lasso around the object"),
    }
}
