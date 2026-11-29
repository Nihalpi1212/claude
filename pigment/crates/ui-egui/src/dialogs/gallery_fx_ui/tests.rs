use std::time::{Duration, Instant};

use craft::ui::patterns::form_dialogs::{HostedParamDialog, ParamKind};
use serde_json::json;

use super::*;
use crate::PhotocraftApp;

const IRIS: &str = "filter.blurGallery.irisBlur";
const SPIN: &str = "filter.blurGallery.spinBlur";
const PATH: &str = "filter.blurGallery.pathBlur";

fn app() -> Box<PhotocraftApp> {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("file.new", json!({"width": 120, "height": 90})).unwrap();
    app
}

fn rows(app: &mut PhotocraftApp, command: &str) -> Vec<Param> {
    let spec = photocraft_engine::commands::find(command).unwrap();
    crate::filter_dialog::params(app, command, spec.params)
}

fn keys(rows: &[Param]) -> Vec<&str> {
    rows.iter().map(|p| p.key.as_str()).collect()
}

fn label<'a>(rows: &'a [Param], key: &str) -> &'a str {
    rows.iter().find(|p| p.key == key).map_or("", |p| p.label.as_str())
}

#[test]
fn the_iris_dialog_shows_effects_and_noise_after_its_pins() {
    let mut app = app();
    let rows = rows(&mut app, IRIS);
    let keys = keys(&rows);
    let at = |key: &str| keys.iter().position(|k| *k == key).unwrap_or_else(|| panic!("{key} in {keys:?}"));
    assert!(at("pins") < at("section:Effects"), "{keys:?}");
    assert_eq!(at("section:Effects") + 1, at("bokehLight"));
    assert!(at("lightRangeHigh") < at("section:Noise"));
    assert_eq!(at("section:Noise") + 1, at("noiseType"));
    assert_eq!(*keys.last().unwrap(), "seed");
    assert!(!keys.contains(&"section:Motion Effects"), "Iris has no Motion Effects");
    for (key, want) in [
        ("bokehLight", "Light Bokeh"),
        ("bokehColor", "Bokeh Color"),
        ("noiseAmount", "Amount"),
        ("noiseHighlights", "Highlights"),
        ("monochromatic", "Monochromatic"),
    ] {
        assert_eq!(label(&rows, key), want);
    }
    let kind = &rows[at("noiseType")].kind;
    let ParamKind::Choice { options, default, .. } = kind else { panic!("noiseType is a menu: {kind:?}") };
    let labels: Vec<&str> = options.iter().map(|(_, l)| l.as_str()).collect();
    assert_eq!(labels, ["Uniform", "Gaussian", "Grain"]);
    assert_eq!(default.as_deref(), Some("gaussian"));
    // Size and Roughness take input with Grain only.
    for key in ["noiseSize", "noiseRoughness"] {
        assert_eq!(rows[at(key)].enabled_when, Some(("noiseType".to_owned(), vec!["grain".into()])), "{key}");
    }
}

#[test]
fn spin_and_path_show_motion_effects() {
    let mut app = app();
    for command in [SPIN, PATH] {
        let rows = rows(&mut app, command);
        let keys = keys(&rows);
        let at = |key: &str| keys.iter().position(|k| *k == key).unwrap_or_else(|| panic!("{command}: {key} in {keys:?}"));
        assert_eq!(at("section:Motion Effects") + 1, at("strobeStrength"), "{command}");
        assert_eq!(label(&rows, "strobeDuration"), "Strobe Flash Duration");
        assert!(at("strobeDuration") < at("section:Noise"));
        assert!(!keys.contains(&"bokehLight") && !keys.contains(&"section:Effects"), "{command}: no Effects");
        if command == SPIN {
            assert!(at("pins") < at("section:Motion Effects"), "{keys:?}");
        }
    }
    // Other filters' rows are left alone.
    let gaussian = rows(&mut app, "filter.blur.gaussianBlur");
    assert!(!gaussian.iter().any(|p| p.key.starts_with("section:")));
}

#[test]
fn the_grain_size_scales_with_the_preview_proxy() {
    let mut p = json!({"noiseSize": 40.0, "noiseAmount": 30.0, "pins": [{"blur": 20.0}]});
    scale_for_proxy(IRIS, &mut p, 4);
    assert_eq!(p["noiseSize"], 10.0);
    assert_eq!(p["noiseAmount"], 30.0, "amounts are not pixels");
    scale_for_proxy(IRIS, &mut p, 1);
    assert_eq!(p["noiseSize"], 10.0);
    let mut other = json!({"noiseSize": 40.0});
    scale_for_proxy("filter.blur.gaussianBlur", &mut other, 4);
    assert_eq!(other["noiseSize"], 40.0);
}

#[test]
fn a_dialog_set_noise_amount_reaches_the_command_on_ok() {
    let mut app = app();
    let ctx = app.ctx().clone();
    let id = crate::filter_dialog::open(&mut app, IRIS).unwrap();
    for (field, value) in [("noiseAmount", json!(40)), ("noiseType", json!("grain")), ("bokehLight", json!(25))] {
        let (request, _reply) = crate::control::ControlRequest::new("ui.dialog.set", json!({"dialog": id, "field": field, "value": value}));
        let crate::control::Reply::Done(v) = crate::control::handle(&mut app, &ctx, &request) else { panic!("ui.dialog.set answers at once") };
        assert_eq!(v["ok"], true, "{field}: {v}");
    }
    let fields = app.framework.dialogs.get_by_id::<HostedParamDialog>(id).unwrap().fields().clone();
    let params = crate::filter_dialog::command_params(IRIS, &fields);
    assert_eq!((params["noiseAmount"].as_f64(), params["noiseType"].as_str(), params["bokehLight"].as_f64()), (Some(40.0), Some("grain"), Some(25.0)));
    crate::dialogs::confirm(&mut app, &ctx, id).unwrap();
    let t0 = Instant::now();
    loop {
        crate::jobs_ui::tick(&mut app, &ctx);
        if let Some((command, params)) = app.session.journal.last().filter(|(c, _)| c == IRIS) {
            assert_eq!(command, IRIS);
            assert_eq!(params["noiseAmount"].as_f64(), Some(40.0), "{params}");
            assert_eq!(params["bokehLight"].as_f64(), Some(25.0), "{params}");
            break;
        }
        assert!(t0.elapsed() < Duration::from_secs(60), "Iris Blur never ran");
        std::thread::sleep(Duration::from_millis(5));
    }
}
