//! Pigment: the Shake Reduction dialog (B13): its rows, the Blur Trace row, the menu row and OK.

use std::time::{Duration, Instant};

use craft::ui::patterns::form_dialogs::{HostedParamDialog, ParamKind};
use serde_json::json;

use super::*;

const W: i32 = 384;
const H: i32 = 320;

/// The algo tests' scene (colour ramps and flat discs), shaken by `shake` px along x (0: sharp).
fn scene(shake: i32) -> Vec<f32> {
    let mut d = vec![0.0f32; (W * H * 4) as usize];
    for y in 0..H {
        for x in 0..W {
            let i = ((y * W + x) * 4) as usize;
            let (fx, fy) = (x as f32 / W as f32, y as f32 / H as f32);
            d[i..i + 4].copy_from_slice(&[(60.0 + 120.0 * fx) / 255.0, (80.0 + 100.0 * fy) / 255.0, (140.0 - 60.0 * fx) / 255.0, 1.0]);
        }
    }
    let mut s = 5u32.wrapping_mul(2_654_435_761).wrapping_add(1);
    let mut rnd = move || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        (s >> 8) as f32 / (1u32 << 24) as f32
    };
    for _ in 0..20 {
        let (cx, cy, r) = (rnd() * W as f32, rnd() * H as f32, 6.0 + rnd() * 40.0);
        let c = [rnd(), rnd(), rnd()];
        for y in 0..H {
            for x in 0..W {
                if (x as f32 - cx).powi(2) + (y as f32 - cy).powi(2) <= r * r {
                    let i = ((y * W + x) * 4) as usize;
                    d[i..i + 3].copy_from_slice(&c);
                }
            }
        }
    }
    if shake < 2 {
        return d;
    }
    let mut o = d.clone();
    let half = shake / 2;
    for y in 0..H {
        for x in 0..W {
            let mut acc = [0.0f32; 3];
            for k in -half..=half {
                let i = ((y * W + (x + k).clamp(0, W - 1)) * 4) as usize;
                (0..3).for_each(|c| acc[c] += d[i + c]);
            }
            let j = ((y * W + x) * 4) as usize;
            (0..3).for_each(|c| o[j + c] = acc[c] / (2 * half + 1) as f32);
        }
    }
    o
}

fn app(shake: i32) -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": W, "height": H})).unwrap();
    app.run("layer.new.layer", json!({})).unwrap();
    let data = scene(shake);
    app.session
        .edit("scene", move |doc, active| {
            doc.layer_mut(active.unwrap()).unwrap().surface_mut().unwrap().write_region(Rect::new(0, 0, W, H), &data);
            Ok(())
        })
        .unwrap();
    app
}

fn dialog_rows(app: &mut PhotocraftApp) -> Vec<Param> {
    let spec = photocraft_engine::commands::find(COMMAND).unwrap();
    crate::filter_dialog::params(app, COMMAND, spec.params)
}

#[test]
fn the_dialog_shows_photoshops_four_rows_and_the_trace() {
    let mut app = app(15);
    let rows = dialog_rows(&mut app);
    let keys: Vec<&str> = rows.iter().map(|p| p.key.as_str()).collect();
    assert_eq!(keys, ["traceBounds", "sourceNoise", "smoothing", "artifactSuppression", TRACE]);
    let labels: Vec<&str> = rows.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(labels, ["Blur Trace Bounds", "Source Noise", "Smoothing", "Artifact Suppression", "Blur Trace"]);
    let ParamKind::Range { min, max, default, .. } = rows[0].kind else { panic!("a slider: {:?}", rows[0].kind) };
    assert_eq!((min, max, default), (10.0, 199.0, 41.0));
    let ParamKind::Choice { options, default, .. } = &rows[1].kind else { panic!("a menu: {:?}", rows[1].kind) };
    let names: Vec<&str> = options.iter().map(|(_, l)| l.as_str()).collect();
    assert_eq!(names, ["Auto", "Low", "Medium", "High"]);
    assert_eq!(default.as_deref(), Some("auto"));
    // Without a document there is nothing to estimate: no trace row.
    let mut empty = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    assert!(!dialog_rows(&mut empty).iter().any(|p| p.key == TRACE));
}

#[test]
fn the_trace_row_shows_the_estimate_and_keeps_it() {
    let mut shaken = app(15);
    let ctx = egui::Context::default();
    let t = source(&mut shaken).expect("a target");
    assert_eq!(search_rect(t.area, t.domain, 41.0), Rect::new(0, 0, W, H), "the canvas, clipped");
    let k = trace(&ctx, &t, 41.0).expect("the 15 px trace");
    assert!((k.length - 15.0).abs() <= 2.0 && (k.angle.rem_euclid(180.0).min(180.0 - k.angle.rem_euclid(180.0))) <= 5.0, "{} px at {}°", k.length, k.angle);
    assert!(caption(Some(&k)).ends_with('°'), "{}", caption(Some(&k)));
    let img = kernel_image(&k);
    assert_eq!(img.size, [k.size, k.size]);
    assert!(img.pixels.iter().any(|p| p.r() == 255), "the peak is white");
    // The same source and bounds come from the context's memory; new bounds estimate again.
    let cached: Cached = ctx.data(|d| d.get_temp(cache_id())).unwrap();
    assert_eq!(cached.key, (t.key, 41.0f32.to_bits()));
    assert!(trace(&ctx, &t, 12.0).is_none(), "12 px bounds cannot hold a 15 px trace");
    // A sharp layer has no trace, and says the filter leaves it alone.
    let mut sharp = app(0);
    let t = source(&mut sharp).unwrap();
    assert!(trace(&ctx, &t, 41.0).is_none());
    assert!(caption(None).starts_with("No blur trace found"));
}

#[test]
fn shake_reduction_sits_after_sharpen_more() {
    let app = app(15);
    let rows = crate::menus::menu_rows(&app);
    let at = |id: &str| rows.iter().position(|r| r.command.id == id).unwrap_or_else(|| panic!("{id} missing"));
    assert_eq!(at(COMMAND), at("filter.sharpen.sharpenMore") + 1);
    let row = &rows[at(COMMAND)];
    assert_eq!(row.path, ["Filter", "Sharpen"]);
    assert_eq!(row.label, "Shake Reduction…");
    assert!(row.enabled);
    assert_eq!(crate::filter_dialog::preview_factor(COMMAND, &json!({}), 4), 1, "previewed at full resolution");
}

#[test]
fn ok_runs_the_filter_with_the_dialogs_values() {
    let mut app = app(15);
    let before = app.session.active().unwrap().history.past_len();
    let ctx = app.ctx().clone();
    let id = crate::filter_dialog::open(&mut app, COMMAND).unwrap();
    // A real frame draws the dialog, and with it the Blur Trace row's estimate.
    crate::canvas::testing::frame(&mut app);
    crate::canvas::testing::frame(&mut app);
    let drawn: Option<Cached> = app.ctx().data(|d| d.get_temp(cache_id()));
    let drawn = drawn.expect("the Blur Trace row ran in the dialog's pass");
    assert!(drawn.trace.as_ref().is_some_and(|k| (k.length - 15.0).abs() <= 2.0), "the row shows the 15 px trace");
    for (field, value) in [("traceBounds", json!(30)), ("sourceNoise", json!("medium")), ("smoothing", json!(10))] {
        let (request, _reply) = crate::control::ControlRequest::new("ui.dialog.set", json!({"dialog": id, "field": field, "value": value}));
        let crate::control::Reply::Done(v) = crate::control::handle(&mut app, &ctx, &request) else { panic!("ui.dialog.set answers at once") };
        assert_eq!(v["ok"], true, "{field}: {v}");
    }
    let fields = app.framework.dialogs.get_by_id::<HostedParamDialog>(id).unwrap().fields().clone();
    let params = crate::filter_dialog::command_params(COMMAND, &fields);
    assert!(params.get(TRACE).is_none(), "the trace row writes no parameter: {params}");
    assert!(photocraft_engine::commands::shake_cmds::validate(&params).is_ok(), "{params}");
    crate::dialogs::confirm(&mut app, &ctx, id).unwrap();
    let t0 = Instant::now();
    loop {
        crate::jobs_ui::tick(&mut app, &ctx);
        if let Some((_, p)) = app.session.journal.last().filter(|(c, _)| c == COMMAND) {
            assert_eq!((p["traceBounds"].as_f64(), p["sourceNoise"].as_str(), p["smoothing"].as_f64()), (Some(30.0), Some("medium"), Some(10.0)), "{p}");
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(120), "Shake Reduction never ran");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(app.session.active().unwrap().history.past_len(), before + 1);
}
