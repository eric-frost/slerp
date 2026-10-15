//! What the Contents panel's Item section draws besides its facts: the
//! pictures in a material's slots, each with its UV set and a larger view
//! on hover.  The facts themselves come from
//! `Contents::details`.

use crate::scene_view::SceneView;
use egui::Ui;
use slerp_scene::TexRef;
use std::collections::HashMap;

/// The pictures of material `m` of the scene in `view`, made small once
/// each and kept in `thumbs` (keyed by scene and texture) while the file
/// stays open.
pub(super) fn material_pictures(
    ui: &mut Ui,
    view: &SceneView,
    m: usize,
    thumbs: &mut HashMap<(u64, usize), egui::TextureHandle>,
) {
    let s = &view.scene;
    let Some(material) = s.materials.get(m) else { return };
    // One thumbnail made per frame at most, so a material with several 4K
    // maps doesn't stall the window.
    let mut budget = 1;
    let ctx = ui.ctx().clone();
    let mut slot = |ui: &mut Ui, label: &str, r: &Option<TexRef>| {
        let Some(r) = r else { return };
        let key = (view.id, r.texture);
        if !thumbs.contains_key(&key)
            && budget > 0
            && let Some(t) = s.textures.get(r.texture)
        {
            budget -= 1;
            let img = slerp_scene::textures::thumbnail(t, 128);
            let color =
                egui::ColorImage::from_rgba_unmultiplied([img.width as usize, img.height as usize], &img.pixels);
            thumbs.insert(
                key,
                ctx.load_texture(format!("mat-{}-{}", view.id, r.texture), color, egui::TextureOptions::LINEAR),
            );
        }
        ui.label(egui::RichText::new(label).weak());
        match (thumbs.get(&key), s.textures.get(r.texture)) {
            (Some(h), Some(t)) => {
                let info = format!(
                    "{} × {}, {} {}, UV set {}",
                    t.width(),
                    t.height(),
                    t.source.container,
                    t.source.format,
                    r.uv_set
                );
                ui.add(egui::Image::new(h).fit_to_exact_size(egui::vec2(64.0, 64.0))).on_hover_ui(|ui| {
                    ui.add(egui::Image::new(h).fit_to_exact_size(egui::vec2(256.0, 256.0)));
                    ui.label(&info);
                });
            }
            _ => {
                crate::app::spinner(ui, 16.0);
                ctx.request_repaint();
            }
        }
        ui.end_row();
    };
    egui::Grid::new("material-pictures").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
        slot(ui, "Base colour map", &material.base_color_texture);
        slot(ui, "Metal-rough map", &material.metallic_roughness_texture);
        slot(ui, "Normal map", &material.normal_texture);
        slot(ui, "Occlusion map", &material.occlusion_texture);
        slot(ui, "Emissive map", &material.emissive_texture);
        slot(ui, "Transmission map", &material.transmission_texture);
        slot(ui, "Thickness map", &material.thickness_texture);
        slot(ui, "Lightmap", &material.lightmap_texture);
        slot(ui, "Height map", &material.height_texture);
    });
    ui.label(egui::RichText::new("Display ▸ Show picks one channel for the whole scene.").weak().small());
}
