//! Pigment (B14): the output routine of `select.refineEdge`, moved here unchanged so Focus Area
//! (`focus_more`) can share it. Upstream's code: `refine_edge`'s `match output.as_str()` block.

use photocraft_algo::matting;
use photocraft_doc::{Document, Layer, LayerContent, LayerMask};
use photocraft_raster::Surface;
use serde_json::{Value, json};

use crate::{EngineError, Result, Session};

/// The output names Select and Mask and Focus Area take.
pub(super) const OUTPUTS: [&str; 6] = ["selection", "layerMask", "newLayer", "newLayerWithMask", "newDocument", "newDocumentWithMask"];

/// Puts `region` out as `output` (one of [`OUTPUTS`]) as one history step called `label`: the
/// selection, a layer mask on the active layer, a new layer (with or without the mask; the source
/// layer is hidden) or a new document (with or without the mask; the source is untouched).
/// `pixels(source, region)` makes the new layer's pixels (Select and Mask's decontamination, or
/// the source unchanged).
pub(super) fn output(s: &mut Session, label: &str, output: &str, region: Option<Surface>, pixels: impl FnOnce(&Surface, &Surface) -> Surface) -> Result<Value> {
    let d = s.active().ok_or(EngineError::NoDocument)?;
    let active = d.active_layer.filter(|id| d.doc.layer(*id).is_some());
    match output {
        "selection" => {
            let selected = s.edit(label, |doc, _| {
                doc.selection = region.clone();
                Ok(doc.selection.is_some())
            })?;
            Ok(json!({ "output": output, "selected": selected }))
        }
        "layerMask" => {
            let id = active.ok_or_else(|| EngineError::Other("no active layer".into()))?;
            s.edit(label, |doc, _| {
                let surface = region.clone().unwrap_or_else(|| photocraft_raster::Surface::new(photocraft_color::PixelFormat::GRAY8));
                crate::extra_cmds::background_to_layer_for_mask(doc, id);
                let existing = doc.layer(id).and_then(|l| l.mask.as_ref()).cloned().unwrap_or_else(LayerMask::reveal_all);
                doc.layer_mut(id).ok_or(EngineError::NoLayer(id))?.mask = Some(LayerMask { surface, ..existing });
                doc.selection = None;
                Ok(())
            })?;
            Ok(json!({ "output": output, "layer": id.0, "selected": false }))
        }
        _ => {
            let id = active.ok_or_else(|| EngineError::Other("no active layer".into()))?;
            let src_layer = d.doc.layer(id).ok_or(EngineError::NoLayer(id))?;
            let src = src_layer.surface().ok_or_else(|| {
                EngineError::Other(format!("the active layer is {} {} layer without pixels", src_layer.content.article(), src_layer.content.kind_name()))
            })?;
            let name = d.doc.copy_name(&src_layer.name);
            let empty = photocraft_raster::Surface::new(photocraft_color::PixelFormat::GRAY8);
            let reg = region.as_ref().unwrap_or(&empty);
            let pixels = pixels(src, reg);
            let with_mask = matches!(output, "newLayerWithMask" | "newDocumentWithMask");
            let (content, mask) = if with_mask {
                (pixels, Some(LayerMask { surface: reg.clone(), ..LayerMask::reveal_all() }))
            } else {
                (matting::masked_copy_surface(&pixels, reg, reg.content_bounds()), None)
            };
            if output.starts_with("newDocument") {
                // Same canvas, colour mode, depth and profile, so the pixels need no conversion.
                let mut doc = Document::new("Untitled", d.doc.size, d.doc.mode, d.doc.depth);
                doc.resolution_dpi = d.doc.resolution_dpi;
                doc.icc_profile = d.doc.icc_profile.clone();
                doc.color_table = d.doc.color_table.clone();
                doc.duotone = d.doc.duotone.clone();
                let mut layer = Layer::new(src_layer.name.clone(), LayerContent::Raster(content));
                layer.mask = mask;
                let layer_id = layer.id;
                doc.layers.push(layer);
                let i = s.add_document(doc, None);
                return Ok(json!({ "output": output, "document": i, "layer": layer_id.0, "selected": false }));
            }
            let new_id = s.edit(label, |doc, act| {
                let mut layer = Layer::new(name, LayerContent::Raster(content));
                layer.mask = mask;
                let nid = doc.insert_above(Some(id), layer);
                if let Some(l) = doc.layer_mut(id) {
                    l.visible = false;
                }
                doc.selection = None;
                *act = Some(nid);
                Ok(nid)
            })?;
            Ok(json!({ "output": output, "layer": new_id.0, "selected": false }))
        }
    }
}
