//! Pigment: [`LensCorrectionWorkspace`], Filter › Lens Correction… as Photoshop lays it out (PORTS-B rows 25–27): the
//! tool strip (Remove Distortion D, Straighten A, Move Grid M, Hand H, Zoom Z) at the start edge, the corrected
//! preview with the grid in the middle, the bar under it (Preview, Show Grid, Size, Color), and the Auto Correction /
//! Custom tabs in the side column with OK and Cancel. The framework has no Lens Correction workspace, so this is
//! Pigment's own [`FullWindowWorkspace`], built from the framework's parts.
//!
//! The fields are `filter.lensCorrection`'s parameters ([`LensFields`], the command's own keys); OK answers them.
//! The grid ([`GridPrefs`]) is a view setting, remembered in the preferences by the adapter, never in the document.

use std::cell::{Cell, RefCell};
use std::sync::{Arc, Mutex};

use craft::behavior::kurbo::{Point, Vec2};
use craft::behavior::{CancelReason, DisplayOrder, ItemSource, Mixed, SelectionChange};
use craft::imaging::ui::wide_angle::PreviewDone;
use craft::theme::Srgba;
use craft::ui::canvas::{CanvasTool, HandTool, NavigationOptions, RasterSource, ToolHost, ViewCommands, ZoomTool};
use craft::ui::canvas_controls::CanvasGrid;
use craft::ui::choice::{Checkbox, Swatch};
use craft::ui::contract::{Bind, CollectionEvent, CommandSet, Entry, Props as _, Remember as _, Show as _, ShowCollection as _, ShowContainer as _};
use craft::ui::dialog::{
    FieldRefusal, FullWindowCanvas, FullWindowDialog, FullWindowSide, FullWindowStatus, FullWindowTitle, FullWindowView, FullWindowWorkspace,
    FullWindowZoomBar, WorkspaceCx, WorkspacePass, serde_fields, set_serde_field,
};
use craft::ui::form::SliderField;
use craft::ui::layout_components::{Row, Stack};
use craft::ui::pickers::Select;
use craft::ui::rails::{LastUsed, RailTool, ToolRail, ToolSlot};
use craft::ui::runtime::commands::{Commands as _, FirePhase};
use craft::ui::runtime::env::{Env, Label};
use craft::ui::runtime::pending::Job;
use craft::ui::runtime::requests::ColorRequest;
use craft::ui::runtime::words::CommonWords;
use craft::ui::sections::{DialogRole, FooterButton};
use craft::ui::style::DataColor;
use craft::ui::tabs::{Tab, TabKind, TabStrip};
use egui::{Color32, Id, Ui};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::PcLensSource;
use super::tools::{DistortionTool, LensEdit, MoveGridTool, Picture, StraightenTool};

/// The key of the Grid Color swatch's colour request.
pub(crate) const GRID_COLOR: &str = "lensCorrection.gridColor";

/// The tools of the strip, one command each, on the workspace's dialog scope: Photoshop's Lens Correction tools.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, CommandSet)]
#[command(prefix = "pigmentLensCorrection", scope = "pigmentLensCorrection")]
pub(crate) enum LensCommands {
    #[command(modal = "in_dialogs", label = "Remove Distortion Tool", icon = "target", kind = "tool", group = "lensCorrectionTools", default = "D")]
    RemoveDistortion,
    #[command(modal = "in_dialogs", label = "Straighten Tool", icon = "ruler", kind = "tool", group = "lensCorrectionTools", default = "A")]
    Straighten,
    #[command(modal = "in_dialogs", label = "Move Grid Tool", icon = "grid", kind = "tool", group = "lensCorrectionTools", default = "M")]
    MoveGrid,
    #[command(modal = "in_dialogs", label = "Hand Tool", icon = "hand", kind = "tool", group = "lensCorrectionTools", default = "H")]
    Hand,
    #[command(modal = "in_dialogs", label = "Zoom Tool", icon = "zoom_in", kind = "tool", group = "lensCorrectionTools", default = "Z")]
    Zoom,
}

/// The tools of the strip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) enum LensTool {
    #[default]
    RemoveDistortion,
    Straighten,
    MoveGrid,
    Hand,
    Zoom,
}

const TOOL_SLOT: [(LensTool, LensCommands); 5] = [
    (LensTool::RemoveDistortion, LensCommands::RemoveDistortion),
    (LensTool::Straighten, LensCommands::Straighten),
    (LensTool::MoveGrid, LensCommands::MoveGrid),
    (LensTool::Hand, LensCommands::Hand),
    (LensTool::Zoom, LensCommands::Zoom),
];

/// `filter.lensCorrection`'s parameters, under the command's keys (`LENS_DOC`), with its defaults.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct LensFields {
    pub(crate) profile: String,
    pub(crate) focal_length: f64,
    pub(crate) correct_distortion: bool,
    pub(crate) correct_vignette: bool,
    #[serde(rename = "correctCA")]
    pub(crate) correct_ca: bool,
    pub(crate) auto_scale: bool,
    pub(crate) edge: String,
    pub(crate) distortion: f64,
    pub(crate) red_cyan: f64,
    pub(crate) green_magenta: f64,
    pub(crate) blue_yellow: f64,
    pub(crate) vignette_amount: f64,
    pub(crate) vignette_midpoint: f64,
    pub(crate) vertical: f64,
    pub(crate) horizontal: f64,
    pub(crate) angle: f64,
    pub(crate) scale: f64,
}

impl Default for LensFields {
    fn default() -> Self {
        LensFields {
            profile: "none".into(),
            focal_length: 0.0,
            correct_distortion: true,
            correct_vignette: true,
            correct_ca: true,
            auto_scale: false,
            edge: "transparency".into(),
            distortion: 0.0,
            red_cyan: 0.0,
            green_magenta: 0.0,
            blue_yellow: 0.0,
            vignette_amount: 0.0,
            vignette_midpoint: 50.0,
            vertical: 0.0,
            horizontal: 0.0,
            angle: 0.0,
            scale: 100.0,
        }
    }
}

pub(crate) const PROFILES: [&str; 3] = ["none", "auto", "generic"];
pub(crate) const EDGES: [&str; 4] = ["transparency", "edgeExtension", "black", "white"];

impl LensFields {
    /// Whether every field is one the command takes in its range (`LENS_DOC`).
    pub(crate) fn valid(&self) -> bool {
        let within = |v: f64, lo: f64, hi: f64| v.is_finite() && (lo..=hi).contains(&v);
        PROFILES.contains(&self.profile.as_str())
            && EDGES.contains(&self.edge.as_str())
            && within(self.focal_length, 0.0, 2000.0)
            && [self.distortion, self.red_cyan, self.green_magenta, self.blue_yellow, self.vignette_amount, self.vertical, self.horizontal]
                .iter()
                .all(|v| within(*v, -100.0, 100.0))
            && within(self.vignette_midpoint, 0.0, 100.0)
            && within(self.angle, -180.0, 180.0)
            && within(self.scale, 50.0, 150.0)
    }

    /// The command's params.
    pub(crate) fn params(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// `angle` turned by `tilt` degrees, folded into −180..=180.
    pub(crate) fn turn(&mut self, tilt: f64) {
        let mut a = self.angle + tilt;
        while a > 180.0 {
            a -= 360.0;
        }
        while a < -180.0 {
            a += 360.0;
        }
        self.angle = (a * 100.0).round() / 100.0;
    }
}

/// The grid under the preview: shown or not, its size in image pixels (8–512) and colour, as the JavaScript Pigment
/// kept them (`settings.lensCorrection`: `grid`, `gridSize` 64, `gridColor` `#808080`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct GridPrefs {
    pub(crate) grid: bool,
    pub(crate) grid_size: u32,
    pub(crate) grid_color: String,
}

impl Default for GridPrefs {
    fn default() -> Self {
        GridPrefs { grid: false, grid_size: 64, grid_color: "#808080".into() }
    }
}

pub(crate) const GRID_SIZES: std::ops::RangeInclusive<u32> = 8..=512;

impl GridPrefs {
    /// Out-of-range values brought into range (a hand-edited preferences file).
    pub(crate) fn sanitized(mut self) -> Self {
        self.grid_size = self.grid_size.clamp(*GRID_SIZES.start(), *GRID_SIZES.end());
        if Srgba::from_hex(&self.grid_color).is_none() {
            self.grid_color = GridPrefs::default().grid_color;
        }
        self
    }

    pub(crate) fn color(&self) -> Srgba {
        Srgba::from_hex(&self.grid_color).unwrap_or(Srgba::rgb(0.5, 0.5, 0.5))
    }
}

/// What a pass reports for the adapter to act on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum LensEvent {
    /// The Grid Color swatch asks for the app's colour picker.
    PickColor(ColorRequest),
}

/// What the dialog body keeps between passes.
#[derive(Clone, Default)]
struct Body {
    view: Option<FullWindowView>,
    tool: LensTool,
    last_used: LastUsed<LensTool>,
    distortion: DistortionTool,
    straighten: StraightenTool,
    move_grid: MoveGridTool,
    hand: Option<HandTool>,
    zoom: Option<ZoomTool>,
    canvas: Option<Id>,
}

/// The tabs of the side column.
struct Tabs;

impl DisplayOrder<usize> for Tabs {
    fn len(&self) -> usize {
        2
    }
    fn key(&self, at: usize) -> usize {
        at
    }
    fn index_of(&self, key: &usize) -> Option<usize> {
        (*key < 2).then_some(*key)
    }
    fn text(&self, at: usize) -> Option<std::borrow::Cow<'_, str>> {
        Some(std::borrow::Cow::Borrowed(if at == 0 { tl!("Auto Correction") } else { tl!("Custom") }))
    }
}

impl ItemSource<usize> for Tabs {}

/// The Lens Correction workspace.
pub(crate) struct LensCorrectionWorkspace {
    pub(crate) fields: LensFields,
    pub(crate) grid: GridPrefs,
    /// Where the grid's lines start from, relative to the image centre, in document pixels (Move Grid).
    pub(crate) grid_offset: [f64; 2],
    pub(crate) preview: bool,
    /// 0 Auto Correction, 1 Custom (Photoshop opens on Custom for manual corrections; the JavaScript Pigment too).
    pub(crate) tab: usize,
    pub(crate) tool: LensTool,
    subject: String,
    size: [u32; 2],
    zoom_percent: f64,
    navigation: NavigationOptions,
    queued: Vec<LensEvent>,
    failed: Option<Label>,
    /// The grid as it is now, shared with the adapter, which saves it with the preferences when the workspace closes.
    pub(crate) remembered: Arc<Mutex<GridPrefs>>,
}

impl LensCorrectionWorkspace {
    pub(crate) fn new(subject: String, size: [u32; 2], fields: LensFields, grid: GridPrefs, remembered: Arc<Mutex<GridPrefs>>) -> Self {
        if let Ok(mut r) = remembered.lock() {
            *r = grid.clone();
        }
        LensCorrectionWorkspace {
            fields,
            grid,
            grid_offset: [0.0, 0.0],
            preview: true,
            tab: 1,
            tool: LensTool::default(),
            subject,
            size,
            zoom_percent: 100.0,
            navigation: NavigationOptions::default(),
            queued: Vec::new(),
            failed: None,
            remembered,
        }
    }

    /// The picked Grid Color.
    pub(crate) fn set_grid_color(&mut self, color: Srgba) {
        self.grid.grid_color = Srgba::rgb(color.r, color.g, color.b).to_hex();
        self.remember();
    }

    fn remember(&self) {
        if let Ok(mut r) = self.remembered.lock() {
            *r = self.grid.clone();
        }
    }

    /// Applies what a tool asked.
    pub(crate) fn apply(&mut self, edit: LensEdit) {
        match edit {
            LensEdit::Distortion(v) if v.is_finite() => self.fields.distortion = v.clamp(-100.0, 100.0),
            LensEdit::Straighten(tilt) if tilt.is_finite() => self.fields.turn(tilt),
            LensEdit::GridOffset(o) if o.iter().all(|v| v.is_finite()) => self.grid_offset = o,
            _ => {}
        }
    }

    /// The grid's lines in canvas units for a canvas of `canvas` pixels: the major step and the origin (the image
    /// centre moved by Move Grid), as the JavaScript Pigment drew it ("one line through the centre, then every size").
    pub(crate) fn grid_geometry(&self, canvas: [u32; 2]) -> (Vec2, Point) {
        let ratio = |c: u32, d: u32| if d == 0 { 1.0 } else { f64::from(c) / f64::from(d) };
        let (kx, ky) = (ratio(canvas[0], self.size[0]), ratio(canvas[1], self.size[1]));
        let step = f64::from(self.grid.grid_size.max(1));
        let origin = Point::new(f64::from(canvas[0]) / 2.0 + self.grid_offset[0] * kx, f64::from(canvas[1]) / 2.0 + self.grid_offset[1] * ky);
        (Vec2::new(step * kx, step * ky), origin)
    }

    /// The tool `command` picks.
    fn pick(command: LensCommands) -> Option<LensTool> {
        TOOL_SLOT.iter().find(|(_, c)| *c == command).map(|(t, _)| *t)
    }
}

fn slider(ui: &mut Ui, label: &'static str, value: &mut f64, range: std::ops::RangeInclusive<f64>) {
    SliderField::new(tl!(label), Bind::bound(value), range).step(1.0).show(ui);
}

fn check(ui: &mut Ui, label: &'static str, value: &mut bool) {
    Checkbox::new(Bind::bound(value)).label(tl!(label)).id_salt(("pigment.lensCorrection", label)).show(ui);
}

fn choice(ui: &mut Ui, label: &'static str, value: &mut String, keys: &[(&'static str, &'static str)]) {
    let entries: Vec<Entry<String>> = keys.iter().map(|(k, l)| Entry::new((*k).to_owned(), Label::from(tl!(*l)))).collect();
    if let Some(picked) =
        Select::new(tl!(label).to_string(), Bind::given(value.clone()), &entries).id_salt(("pigment.lensCorrection", label)).show(ui).value().cloned()
    {
        *value = picked;
    }
}

/// The Auto Correction tab.
fn auto_tab(ui: &mut Ui, f: &mut LensFields) {
    check(ui, "Geometric Distortion", &mut f.correct_distortion);
    check(ui, "Chromatic Aberration", &mut f.correct_ca);
    check(ui, "Vignette", &mut f.correct_vignette);
    check(ui, "Auto Scale Image", &mut f.auto_scale);
    choice(
        ui,
        "Edge",
        &mut f.edge,
        &[("transparency", "Transparency"), ("edgeExtension", "Edge Extension"), ("black", "Black Color"), ("white", "White Color")],
    );
    choice(ui, "Lens Profile", &mut f.profile, &[("none", "None"), ("auto", "Auto (from the camera data)"), ("generic", "Generic")]);
    SliderField::new(tl!("Focal Length"), Bind::bound(&mut f.focal_length), 0.0..=400.0).step(1.0).show(ui);
}

/// The Custom tab: Photoshop's order.
fn custom_tab(ui: &mut Ui, f: &mut LensFields) {
    slider(ui, "Remove Distortion", &mut f.distortion, -100.0..=100.0);
    slider(ui, "Fix Red/Cyan Fringe", &mut f.red_cyan, -100.0..=100.0);
    slider(ui, "Fix Green/Magenta Fringe", &mut f.green_magenta, -100.0..=100.0);
    slider(ui, "Fix Blue/Yellow Fringe", &mut f.blue_yellow, -100.0..=100.0);
    slider(ui, "Vignette Amount", &mut f.vignette_amount, -100.0..=100.0);
    slider(ui, "Vignette Midpoint", &mut f.vignette_midpoint, 0.0..=100.0);
    slider(ui, "Vertical Perspective", &mut f.vertical, -100.0..=100.0);
    slider(ui, "Horizontal Perspective", &mut f.horizontal, -100.0..=100.0);
    SliderField::new(tl!("Angle"), Bind::bound(&mut f.angle), -180.0..=180.0).step(0.01).show(ui);
    slider(ui, "Scale", &mut f.scale, 50.0..=150.0);
}

impl FullWindowWorkspace for LensCorrectionWorkspace {
    type Source = PcLensSource;
    type Event = LensEvent;
    type Result = Value;

    const KEY: &'static str = photocraft_engine::lens_cmds::LENS;

    fn show(&mut self, ui: &mut Ui, cx: WorkspaceCx<'_, PcLensSource>) -> WorkspacePass<LensEvent, Value> {
        let WorkspaceCx { source, revision, open, hold_ok, ok_waits, .. } = cx;
        let env = Env::of(ui);
        let title: Label = FullWindowTitle::new(tl!("Lens Correction")).subject(self.subject.clone()).zoom(self.zoom_percent).label(&env);
        let common = env.words::<CommonWords>();
        let ctx = ui.ctx().clone();

        let before = (self.fields.clone(), self.grid.clone());
        let snapshot = self.fields.params();
        let navigation = self.navigation;
        let size = self.size;
        let fields = RefCell::new(self.fields.clone());
        let grid = RefCell::new(self.grid.clone());
        let preview = Cell::new(self.preview);
        let tab = Cell::new(self.tab);
        let tool = Cell::new(self.tool);
        let edits = RefCell::new(Vec::<LensEdit>::new());
        let events = RefCell::new(std::mem::take(&mut self.queued));
        let zoom_percent = Cell::new(self.zoom_percent);
        let shown_canvas = Cell::new(None);
        let failed = self.failed.clone();
        let workspace = &*self;

        let ok = FooterButton::new(common.ok.clone(), DialogRole::Accept).stays_open(hold_ok).enabled(!ok_waits);
        let shown = FullWindowDialog::new(title)
            .opened(open)
            .command_scope(LensCommands::SCOPE)
            .buttons([ok, FooterButton::new(common.cancel.clone(), DialogRole::Cancel)])
            .sides(|ui, cx| {
                let key = (snapshot.to_string(), revision);
                let status = cx.pending(key, || source.preview_job(&snapshot)).clone();
                FullWindowSide::new(tl!("Lens Correction")).show(ui, |ui, _| {
                    let strip = TabStrip::new(tl!("Lens Correction"))
                        .kind(TabKind::Text)
                        .shown(tab.get())
                        .show_items(ui, &Tabs, &mut |key, _| Tab::new(Label::from(if *key == 0 { tl!("Auto Correction") } else { tl!("Custom") })));
                    for event in strip.response.events {
                        if let CollectionEvent::Selection(SelectionChange::Set(keys)) = event
                            && let Some(key) = keys.into_iter().last()
                        {
                            tab.set(key.min(1));
                        }
                    }
                    let mut f = fields.borrow_mut();
                    if tab.get() == 0 {
                        auto_tab(ui, &mut f)
                    } else {
                        custom_tab(ui, &mut f)
                    }
                    if let Some(reason) = &failed {
                        craft::ui::display::Text::new(reason.clone()).show(ui);
                    }
                    FullWindowStatus::of(&status).show(ui);
                });
            })
            .show(ui, |ui, cx| {
                let mut body = cx.keep::<Body>().clone();
                body.tool = tool.get();
                let slots: Vec<ToolSlot<LensTool>> =
                    TOOL_SLOT.iter().zip(0..).map(|(&(t, command), slot)| ToolSlot::new(slot, vec![RailTool::new(t, command)])).collect();
                let mut next = None;
                while let Some((command, fired)) = cx.take_command::<LensCommands>() {
                    if fired.phase != FirePhase::Release {
                        next = LensCorrectionWorkspace::pick(command).or(next);
                    }
                }
                let mut view = body.view.take().unwrap_or_else(FullWindowView::new);
                while let Some((command, _)) = cx.take_command::<ViewCommands>() {
                    view.apply(command);
                }
                let corrected = source.corrected().filter(|_| preview.get() && !body.distortion.dragging());
                let shown_source: &dyn RasterSource = corrected.unwrap_or(source.original());
                let canvas_size = shown_source.size();
                let pixels = [canvas_size.width, canvas_size.height];
                let picture = Picture::new(pixels, size);
                body.distortion.picture(picture, fields.borrow().distortion);
                body.straighten.picture(picture);
                body.move_grid.picture(picture, workspace.grid_offset);

                Row::new().fill().show(ui, |ui, _| {
                    let rail = ToolRail::new(tl!("Tools"), &slots, &body.tool, &body.last_used).show_column(ui, |_, _| {});
                    next = rail.select.or(next);
                    if let Some(last_used) = rail.last_used {
                        body.last_used = last_used;
                    }
                    if let Some(t) = next.take().filter(|t| *t != body.tool) {
                        end_gesture(&ctx, &mut body, CancelReason::Removed);
                        body.tool = t;
                    }
                    let g = grid.borrow().clone();
                    let (spacing, origin) = workspace.grid_geometry(pixels);
                    Stack::new()
                        .fill()
                        .footer(|ui, _| {
                            Row::new().show(ui, |ui, _| {
                                let mut on = preview.get();
                                check(ui, "Preview", &mut on);
                                preview.set(on);
                                let mut g = grid.borrow_mut();
                                check(ui, "Show Grid", &mut g.grid);
                                let mut size = f64::from(g.grid_size);
                                SliderField::new(tl!("Size"), Bind::bound(&mut size), 8.0..=512.0).step(1.0).show(ui);
                                g.grid_size = (size.round() as u32).clamp(*GRID_SIZES.start(), *GRID_SIZES.end());
                                let color = g.color();
                                let swatch =
                                    Swatch::new(tl!("Color"), Mixed::Same(color)).picker(GRID_COLOR).id_salt("pigment.lensCorrection.gridColor").show(ui);
                                if let Some(request) = swatch.pick_color {
                                    events.borrow_mut().push(LensEvent::PickColor(request.title(tl!("Grid Color"))));
                                }
                            });
                        })
                        .show(ui, |ui, _| {
                            FullWindowZoomBar::new(Bind::bound(&mut view)).show(ui);
                            let active: &mut dyn CanvasTool = match body.tool {
                                LensTool::RemoveDistortion => &mut body.distortion,
                                LensTool::Straighten => &mut body.straighten,
                                LensTool::MoveGrid => &mut body.move_grid,
                                LensTool::Hand => {
                                    let t = body.hand.get_or_insert_with(|| HandTool::new(navigation));
                                    t.options = navigation;
                                    t
                                }
                                LensTool::Zoom => {
                                    let t = body.zoom.get_or_insert_with(|| ZoomTool::new(navigation));
                                    t.options = navigation;
                                    t
                                }
                            };
                            let out = FullWindowCanvas::new(Bind::bound(&mut view), shown_source)
                                .navigation(navigation)
                                .tool(active)
                                .controls(|ui, rect| {
                                    if g.grid {
                                        let c: Color32 = g.color().into();
                                        CanvasGrid::new(tl!("Grid")).spacing(spacing).origin(origin).color(DataColor::new(c)).show_at(ui, rect);
                                    }
                                })
                                .show(ui);
                            zoom_percent.set(view.zoom_percent());
                            body.canvas = Some(out.response.id);
                            shown_canvas.set(body.canvas);
                        });
                    let mut e = edits.borrow_mut();
                    e.extend(body.distortion.take_edits());
                    e.extend(body.straighten.take_edits());
                    e.extend(body.move_grid.take_edits());
                });
                tool.set(body.tool);
                body.view = Some(view);
                *cx.keep::<Body>() = body;
            });

        self.fields = fields.into_inner();
        self.grid = grid.into_inner();
        self.preview = preview.get();
        self.tab = tab.get();
        self.tool = tool.get();
        self.zoom_percent = zoom_percent.get();
        for edit in edits.into_inner() {
            self.apply(edit);
        }
        if !self.fields.valid() {
            self.fields = before.0.clone();
        }
        if self.grid != before.1 {
            self.remember();
        }
        if (self.fields.clone(), self.grid.clone()) != before {
            ui.ctx().request_repaint();
        }
        let events = events.into_inner();
        let held = (hold_ok && shown.output.picked == Some(0)).then(|| self.fields.params());
        let result = shown.output.result(|| self.fields.params());
        WorkspacePass::new(shown.output.response.clone(), events).result(result).held(held).canvas(shown_canvas.get())
    }

    fn json_fields(&self, _source: &PcLensSource) -> Option<Value> {
        let mut fields = serde_fields(&self.fields)?;
        let map = fields.as_object_mut()?;
        if let Some(Value::Object(grid)) = serde_fields(&self.grid) {
            map.extend(grid);
        }
        map.insert("gridOffset".into(), serde_json::json!(self.grid_offset));
        map.insert("preview".into(), Value::Bool(self.preview));
        map.insert("tab".into(), Value::String(if self.tab == 0 { "auto" } else { "custom" }.into()));
        map.insert("tool".into(), Value::String(format!("{:?}", self.tool)));
        Some(fields)
    }

    fn set_json_field(&mut self, _ctx: &egui::Context, _source: &PcLensSource, field: &str, value: Value) -> Result<(), String> {
        let refuse = |value: &Value| FieldRefusal::Rejects(value).message(field);
        match field {
            "preview" => self.preview = value.as_bool().ok_or_else(|| refuse(&value))?,
            "tab" => {
                self.tab = match value.as_str() {
                    Some("auto") => 0,
                    Some("custom") => 1,
                    _ => return Err(refuse(&value)),
                }
            }
            "grid" | "gridSize" | "gridColor" => {
                let mut next = self.grid.clone();
                set_serde_field(&mut next, field, value.clone())?;
                if !GRID_SIZES.contains(&next.grid_size) || Srgba::from_hex(&next.grid_color).is_none() {
                    return Err(refuse(&value));
                }
                self.grid = next;
                self.remember();
            }
            "gridOffset" => {
                let o: [f64; 2] = serde_json::from_value(value.clone()).map_err(|_| refuse(&value))?;
                if !o.iter().all(|v| v.is_finite()) {
                    return Err(refuse(&value));
                }
                self.grid_offset = o;
            }
            "straighten" => {
                // A line in document pixels, as the command's own `straighten` takes it: what the tool does.
                let [a, b]: [[f64; 2]; 2] = serde_json::from_value(value.clone()).map_err(|_| refuse(&value))?;
                let tilt = photocraft_algo::lens::straighten_angle(a, b);
                if !tilt.is_finite() {
                    return Err(refuse(&value));
                }
                self.fields.turn(tilt);
            }
            _ => {
                let mut next = self.fields.clone();
                set_serde_field(&mut next, field, value.clone())?;
                if !next.valid() {
                    return Err(refuse(&value));
                }
                self.fields = next;
            }
        }
        Ok(())
    }

    fn confirm(&mut self, _ctx: &egui::Context, _source: &PcLensSource) -> Option<Value> {
        Some(self.fields.params())
    }

    fn ok_failed(&mut self, reason: Label) {
        self.failed = Some(reason);
    }

    fn closed(&mut self, _ctx: &egui::Context) {
        self.remember();
    }
}

/// Ends the gesture the active tool holds before the tool is replaced.
fn end_gesture(ctx: &egui::Context, body: &mut Body, reason: CancelReason) {
    let Some(canvas) = body.canvas else { return };
    match body.tool {
        LensTool::RemoveDistortion => ToolHost::new().cancel(ctx, canvas, &mut body.distortion, reason),
        LensTool::Straighten => ToolHost::new().cancel(ctx, canvas, &mut body.straighten, reason),
        LensTool::MoveGrid => ToolHost::new().cancel(ctx, canvas, &mut body.move_grid, reason),
        LensTool::Hand => body.hand.as_mut().is_some_and(|t| ToolHost::new().cancel(ctx, canvas, t, reason)),
        LensTool::Zoom => body.zoom.as_mut().is_some_and(|t| ToolHost::new().cancel(ctx, canvas, t, reason)),
    };
}

/// The preview job's result type, shared with the adapter.
pub(crate) type PreviewJob = Job<PreviewDone, String>;
