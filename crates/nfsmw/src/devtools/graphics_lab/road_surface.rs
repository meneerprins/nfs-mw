//! Road surface detail and road paint controls (`docs/specs/road-surface-detail.md`), on the Materials tab.
use super::*;

pub(super) fn show(ui: &mut egui::Ui, lab: &mut GraphicsLab, settings: &Settings) {
    let defaults = profiles::defaults(settings);
    let lighting = &defaults.appearance.lighting;
    let options = &mut lab.options;
    controls::checkbox(ui, &mut options.road_detail, "Asphalt detail (experimental)", lighting.road_detail)
        .on_hover_text("Adds fine stone and grit relief to asphalt roads up close, on top of the original road textures: their colour, cracks, patches and markings stay as they are. Fades out with distance. Uses the CC0 Poly Haven \"Asphalt 03\" material. Roughness variation shows with Roughness-based world highlights.");
    ui.add_enabled_ui(options.road_detail, |ui| {
        controls::slider(ui, &mut options.road_detail_strength, 0.0..=3.0, "Detail strength", lighting.road_detail_strength);
        controls::slider(ui, &mut options.road_detail_scale, 0.25..=4.0, "Detail tile size (m)", lighting.road_detail_scale)
            .on_hover_text("World size of one repeat of the detail. The source material covers about 2 m; smaller tiles give finer grit.");
        controls::slider(
            ui,
            &mut options.road_detail_distance,
            5.0..=120.0,
            "Detail fade distance (m)",
            lighting.road_detail_distance,
        );
    });
    controls::checkbox(ui, &mut options.road_paint, "Road paint material (experimental)", lighting.road_paint)
        .on_hover_text("Treats the painted lines and crosswalks as their own material: no asphalt grit, a slightly smoother finish, a glossier film when wet, and a glow back towards your own headlights at night, like the glass beads of real road paint.");
    ui.add_enabled_ui(options.road_paint, |ui| {
        controls::slider(
            ui,
            &mut options.road_paint_retroreflection,
            0.0..=3.0,
            "Paint retroreflection",
            lighting.road_paint_retroreflection,
        )
        .on_hover_text("How brightly the lines return headlight light. 1 is a typical dry marking; water reduces it.");
    });
}
