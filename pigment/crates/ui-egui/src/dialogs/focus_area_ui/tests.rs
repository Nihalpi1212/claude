use craft::ui::dialog::StackDialog as _;
use craft::ui::patterns::form_dialogs::HostedParamDialog;
use egui::vec2;
use egui_kittest::Harness;
use photocraft_geom::Rect;
use serde_json::json;

use super::*;
use crate::app::framework::BuildApp as _;
use crate::smart_filter_dialog::tests::{cancel, confirm, open_count, pass, set};

fn hash(x: i32, y: i32) -> f32 {
    let mut v = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 12;
    (v & 0xFFFF) as f32 / 65535.0
}

/// A `w × h` document whose left half is a sharp texture and right half the same texture blurred.
fn app_sized(w: i32, h: i32) -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": w, "height": h})).unwrap();
    let tex: Vec<f32> = (0..w * h).map(|i| hash(i % w, i / w)).collect();
    let blurred: Vec<f32> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let mut a = 0.0;
            for dy in -4..=4 {
                for dx in -4..=4 {
                    a += tex[((y + dy).clamp(0, h - 1) * w + (x + dx).clamp(0, w - 1)) as usize];
                }
            }
            a / 81.0
        })
        .collect();
    app.session
        .edit("paint", |doc, _| {
            let bg = doc.layers[0].surface_mut().unwrap();
            let n = bg.channels();
            let mut data = Vec::new();
            for i in 0..(w * h) as usize {
                let v = if (i as i32 % w) < w / 2 { tex[i] } else { 0.5 + (blurred[i] - 0.5) * 3.0 };
                let v = v.clamp(0.0, 1.0);
                data.extend_from_slice(&[v, v, v][..n.min(3)]);
                if n == 4 {
                    data.push(1.0);
                }
            }
            bg.write_region(Rect::new(0, 0, w, h), &data);
            Ok(())
        })
        .unwrap();
    app
}

fn app() -> Box<PhotocraftApp> {
    app_sized(160, 100)
}

fn opened(app: &mut PhotocraftApp) -> DialogId {
    let id = open(app).unwrap();
    pass(app);
    id
}

fn past(app: &PhotocraftApp) -> usize {
    app.session.active().unwrap().history.past_len()
}

fn cov(app: &PhotocraftApp, x: i32, y: i32) -> f32 {
    app.session.active().unwrap().doc.selection.as_ref().map_or(0.0, |s| s.sample_channel(x, y, 0))
}

fn field_number(app: &PhotocraftApp, id: DialogId, key: &str) -> Option<f64> {
    app.framework.dialogs.get_by_id::<HostedParamDialog>(id)?.fields().number(key)
}

#[test]
fn the_menu_opens_the_dialog_and_params_run_the_command() {
    let mut app = app();
    let ctx = app.ctx().clone();
    let reply = crate::menus::invoke(&mut app, &ctx, COMMAND, json!({})).unwrap();
    assert!(reply.get("dialog").is_some(), "{reply}");
    assert!(app.focus_area.is_some());
    assert!(app.framework.dialogs.get::<HostedParamDialog>().and_then(|d| d.key()) == Some(COMMAND));
    // With params the engine runs at once, with no dialog.
    let mut other = self::app();
    let ctx = other.ctx().clone();
    crate::menus::invoke(&mut other, &ctx, COMMAND, json!({"autoRange": true})).unwrap();
    assert!(other.focus_area.is_none());
    assert!(cov(&other, 20, 50) >= 0.5 && cov(&other, 140, 50) < 0.5);
}

#[test]
fn the_view_changes_the_preview_document() {
    let mut app = app();
    let id = opened(&mut app);
    let layers = app.session.active().unwrap().doc.layer_count();
    let shown = |app: &mut PhotocraftApp, view: &str| {
        set(app, id, "view", json!(view));
        display_doc(app, 0)
    };
    let (on_black, k_black) = shown(&mut app, "onBlack").expect("On Black shows a view");
    assert!(on_black.layer_count() > layers, "a veil over the unfocused area");
    let (overlay, k_overlay) = shown(&mut app, "overlay").expect("Overlay shows a view");
    assert_ne!(k_black, k_overlay);
    let flat = |d: &Document| photocraft_compose::flatten_to_surface(d, PixelFormat::RGBA8, None).pixel(140, 50);
    assert_ne!(flat(&on_black), flat(&overlay));
    // The blurred half is dark On Black; the sharp half shows the image.
    assert!(flat(&on_black)[0] < 0.1, "{:?}", flat(&on_black));
    assert!(shown(&mut app, "revealLayer").is_none(), "Reveal Layer shows the layer as it is");
    assert!(shown(&mut app, "marchingAnts").is_none(), "Marching Ants shows the image and the ants");
    let (on_layers, _) = shown(&mut app, "onLayers").expect("On Layers masks the layer");
    assert!(flat(&on_layers)[3] < 0.1, "the unfocused area is transparent");
    // The preview never touches the document.
    assert!(app.session.active().unwrap().doc.selection.is_none());
    assert_eq!(past(&app), 1);
    assert!(coverage(&mut app).is_some());
}

#[test]
fn auto_shows_the_picked_values_and_ok_journals_the_fields() {
    let mut app = app();
    let id = opened(&mut app);
    assert!(display_doc(&mut app, 0).is_some());
    let picked = field_number(&app, id, "range").unwrap();
    assert!((0.0..=100.0).contains(&picked));
    assert_ne!(picked, 50.0, "Auto wrote the range it picked");
    set(&mut app, id, "softenEdge", json!(true));
    set(&mut app, id, "output", json!("newLayerWithMask"));
    let before = past(&app);
    confirm(&mut app, id);
    assert_eq!(open_count(&app), 0);
    assert!(app.focus_area.is_none());
    assert_eq!(past(&app), before + 1, "one history step");
    let (command, sent) = app.session.journal.last().cloned().unwrap();
    assert_eq!(command, COMMAND);
    assert_eq!(sent, json!({"autoRange": true, "autoNoise": true, "softenEdge": true, "output": "newLayerWithMask"}));
    let st = app.session.active().unwrap();
    assert_eq!(st.doc.layer_count(), 2);
    assert!(st.doc.layer(st.active_layer.unwrap()).unwrap().mask.is_some());
}

#[test]
fn manual_values_reach_the_engine_as_fractions() {
    let mut app = app();
    let id = opened(&mut app);
    for (k, v) in [("autoRange", json!(false)), ("range", json!(40.0)), ("autoNoise", json!(false)), ("noise", json!(10.0))] {
        set(&mut app, id, k, v);
    }
    confirm(&mut app, id);
    let (_, sent) = app.session.journal.last().cloned().unwrap();
    assert_eq!(sent, json!({"autoRange": false, "range": 0.4, "autoNoise": false, "noise": 0.1, "softenEdge": false, "output": "selection"}));
    assert!(cov(&app, 20, 50) >= 0.5);
}

#[test]
fn select_and_mask_takes_the_focus_selection() {
    let mut app = app();
    let id = opened(&mut app);
    let ctx = app.ctx().clone();
    footer(&mut app, &ctx, id, SELECT_AND_MASK);
    pass(&mut app);
    assert!(app.focus_area.is_none());
    assert!(app.framework.dialogs.get_by_id::<HostedParamDialog>(id).is_none(), "Focus Area closed");
    assert!(cov(&app, 20, 50) >= 0.5 && cov(&app, 140, 50) < 0.5, "the focus area is the selection");
    assert_eq!(app.session.active().unwrap().history.undo_label(), Some("Focus Area"));
    assert!(app.select_mask_target.is_some(), "Select and Mask is open");
}

#[test]
fn cancel_leaves_the_document_untouched() {
    let mut app = app();
    app.run("select.rect", json!({"x": 100, "y": 10, "width": 20, "height": 20})).unwrap();
    let before = (past(&app), app.session.active().unwrap().revision);
    let id = opened(&mut app);
    assert!(display_doc(&mut app, 0).is_some());
    cancel(&mut app, id);
    assert!(app.focus_area.is_none());
    assert_eq!((past(&app), app.session.active().unwrap().revision), before);
    assert!(cov(&app, 110, 20) > 0.99 && cov(&app, 20, 50) == 0.0, "the selection is as it was");
    assert!(display_doc(&mut app, 0).is_none());
}

#[test]
fn outputs_follow_the_active_layer() {
    let mut doc = Document::new("d", photocraft_doc::Size::new(10, 10), photocraft_color::ColorMode::Rgb, photocraft_color::SampleType::U8);
    assert_eq!(outputs_for(&doc, None), vec!["selection"]);
    doc.layers.push(Layer::new("fill", photocraft_doc::LayerContent::Fill(photocraft_doc::Fill::Solid(photocraft_color::Color::WHITE))));
    let id = doc.layers[0].id;
    assert_eq!(outputs_for(&doc, Some(id)), vec!["selection", "layerMask"]);
    let app = app();
    let st = app.session.active().unwrap();
    assert_eq!(outputs_for(&st.doc, st.active_layer).len(), 6);
}

#[test]
fn a_reduced_preview_is_scaled_back_to_the_document() {
    let mut sel = Surface::new(PixelFormat::GRAY8);
    sel.fill_rect(Rect::new(2, 2, 6, 6), &[1.0]);
    let up = upsample(&sel, 4, [10, 10], [40, 40]);
    assert!(up.sample_channel(16, 16, 0) > 0.99);
    assert_eq!(up.sample_channel(2, 2, 0), 0.0);
    assert_eq!(up.sample_channel(38, 38, 0), 0.0);
    let edge = up.sample_channel(8, 16, 0);
    assert!(edge > 0.0 && edge < 1.0, "a soft step at the edge: {edge}");
    assert_eq!(upsample(&sel, 1, [10, 10], [10, 10]).sample_channel(3, 3, 0), 1.0);
    // A large document previews on a copy reduced to about 2.5 MP.
    let mut big = app_sized(2400, 2200);
    let id = opened(&mut big);
    assert!(display_doc(&mut big, 0).is_some());
    let c = coverage(&mut big).expect("focus found");
    assert!(c.sample_channel(300, 1100, 0) > 0.5 && c.sample_channel(2100, 1100, 0) < 0.5);
    cancel(&mut big, id);
}

#[test]
fn the_canvas_shows_the_dialog_and_its_views() {
    let mut app = app_sized(400, 300);
    app.sync_views();
    app.ui.extras.rulers = false;
    let mut h = Harness::builder().with_context(app.ctx().clone()).with_size(vec2(1400.0, 800.0)).with_step_dt(1.0 / 60.0).build_app(
        |ui, app: &mut PhotocraftApp| {
            let ctx = ui.ctx().clone();
            if !ctx.fonts(|f| f.families().contains(&egui::FontFamily::Name("medium".into()))) {
                return;
            }
            egui::CentralPanel::default().show(ui, |ui| crate::canvas::document_area(app, ui));
            crate::dialogs::run(app, ui);
        },
        app,
    );
    PhotocraftApp::setup_context(&h.ctx, crate::theme::AppTheme::pro());
    h.run_steps(4);
    let id = open(h.state_mut()).unwrap();
    for view in ["overlay", "marchingAnts", "onBlack", "revealLayer", "onLayers", "blackWhite", "onWhite"] {
        let ctx = h.ctx.clone();
        h.state_mut().framework.dialogs.set_json_field(&ctx, id, "view", json!(view)).unwrap();
        h.run_steps(2);
        assert!(h.state().focus_area.as_ref().is_some_and(|s| s.preview.is_some()), "{view}: the canvas built the preview");
    }
    let app = h.state_mut();
    confirm(app, id);
    assert!(app.session.active().unwrap().doc.selection.is_some());
}
