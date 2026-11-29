//! Road surface detail, road variation and road paint controls (`docs/specs/road-surface-detail.md`), on the Materials tab.
use super::*;

pub(super) fn show(ui: &mut egui::Ui, lab: &mut GraphicsLab, settings: &Settings) {
    let defaults = profiles::defaults(settings);
    let lighting = &defaults.appearance.lighting;
    let options = &mut lab.options;
    controls::checkbox(ui, &mut options.road_detail, "Asphalt detail (experimental)", lighting.road_detail)
        .on_hover_text("Adds fine stone and grit relief to asphalt roads up close, on top of the original road textures: their colour, cracks, patches and markings stay as they are. Fades out with distance. Uses the CC0 Poly Haven \"Asphalt 03\" material. Roughness variation shows with Roughness-based world highlights.");
    // Each option's settings show only while it is on, so the Materials tab stays short.
    if options.road_detail {
        controls::slider(
            ui,
            &mut options.road_detail_strength,
            0.0..=3.0,
            "Detail strength",
            lighting.road_detail_strength,
        );
        controls::slider(ui, &mut options.road_detail_scale, 0.25..=4.0, "Detail tile size (m)", lighting.road_detail_scale)
            .on_hover_text("World size of one repeat of the detail. The source material covers about 2 m; smaller tiles give finer grit.");
        controls::slider(
            ui,
            &mut options.road_detail_distance,
            5.0..=120.0,
            "Detail fade distance (m)",
            lighting.road_detail_distance,
        );
    }
    controls::checkbox(ui, &mut options.road_variation, "Road variation (experimental)", lighting.road_variation)
        .on_hover_text("Varies the asphalt's tone, grime, gloss and grit and the wear of the paint across the city, so lanes that share a texture and its 40 m repeat stop looking identical. Low-frequency and balanced: the road is as bright on average as without it.");
    if options.road_variation {
        controls::slider(
            ui,
            &mut options.road_variation_strength,
            0.0..=2.0,
            "Variation strength",
            lighting.road_variation_strength,
        );
        controls::slider(
            ui,
            &mut options.road_variation_scale,
            10.0..=120.0,
            "Variation size (m)",
            lighting.road_variation_scale,
        )
        .on_hover_text("Size of the largest patches; smaller ones are a third and a ninth of it.");
        controls::checkbox(
            ui,
            &mut options.road_variation_wheel_paths,
            "Wheel paths",
            lighting.road_variation_wheel_paths,
        )
        .on_hover_text("Slightly polished tyre tracks and a darker lane centre on the lane strips.");
        controls::checkbox(ui, &mut options.road_variation_paint, "Paint wear and dirt", lighting.road_variation_paint)
            .on_hover_text("Crosswalk bars and stripes worn where tyres roll, scuffed and faded stretches, dirt towards the gutter, cracks through the paint and faint older lines.");
        controls::checkbox(ui, &mut options.road_variation_stains, "Oil, tar and rubber", lighting.road_variation_stains)
            .on_hover_text("Oil drips down the lane centres (with a thin-film sheen when wet), glossy tar-sealed cracks, tyre rubber where cars wait at crossings and junctions, and occasional skid marks.");
        controls::checkbox(ui, &mut options.road_variation_leaves, "Fallen leaves", lighting.road_variation_leaves)
            .on_hover_text("Scattered leaves of varied shape, hue and turn along kerbs, gutters and lane edges and in the quiet parts of junctions, out of the wheel paths; darker and glossier in the rain.");
    }
    controls::checkbox(ui, &mut options.road_paint, "Road paint material (experimental)", lighting.road_paint)
        .on_hover_text("Treats the painted lines and crosswalks as their own material: no asphalt grit, a slightly smoother finish, a glossier film when wet, and a glow back towards your own headlights at night, like the glass beads of real road paint.");
    if options.road_paint {
        controls::slider(
            ui,
            &mut options.road_paint_retroreflection,
            0.0..=3.0,
            "Paint retroreflection",
            lighting.road_paint_retroreflection,
        )
        .on_hover_text("How brightly the lines return headlight light. 1 is a typical dry marking; water reduces it.");
        controls::checkbox(ui, &mut options.road_paint_markers, "Raised markers", lighting.road_paint_markers)
            .on_hover_text("Raised retroreflective markers (Botts' dots) along the yellow centre lines, which light up in your headlights.");
    }
}
