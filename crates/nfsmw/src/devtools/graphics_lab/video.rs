//! Window, pacing and reconstruction controls; renderer selection stays in Video options.
use super::{GraphicsLab, view::choice};
use crate::settings::appearance::reconstruction::ReconstructionPreset;
use crate::settings::{Monitor, RenderScale, Resolution, Settings, UpscaleMode, UpscaleQuality, WindowMode};

pub(super) fn show(ui: &mut egui::Ui, lab: &GraphicsLab, settings: &mut Settings) {
    if super::view::blackbox(lab, settings) {
        choice(ui, "Graphics API (after restart)", &mut settings.backend, &blackbox_gfx::GraphicsApi::ALL);
        ui.small("Save for startup and restart to change API. Native DLSS supports Vulkan and DX12.");
    }
    choice(
        ui,
        "Window mode",
        &mut settings.window_mode,
        &[WindowMode::Windowed, WindowMode::Borderless, WindowMode::Exclusive],
    );
    let mut monitors = vec![Monitor::Current, Monitor::Primary];
    if let Monitor::Index(index) = settings.monitor {
        monitors.push(Monitor::Index(index));
    }
    choice(ui, "Monitor", &mut settings.monitor, &monitors);
    let mut indexed = matches!(settings.monitor, Monitor::Index(_));
    if ui.checkbox(&mut indexed, "Choose monitor by index").changed() {
        settings.monitor = match indexed {
            true => Monitor::Index(0),
            false => Monitor::Current,
        };
    }
    if let Monitor::Index(index) = &mut settings.monitor {
        ui.horizontal(|ui| {
            ui.label("Monitor index (zero-based)");
            ui.add(egui::DragValue::new(index).range(0..=31));
        });
    }
    let sizes = [
        (1280, 720),
        (1600, 900),
        (1920, 1080),
        (1920, 1200),
        (2560, 1440),
        (2560, 1600),
        (3440, 1440),
        (3840, 2160),
        (5120, 1440),
        (5120, 2160),
        (7680, 4320),
    ];
    let mut resolutions = vec![Resolution::Native];
    resolutions.extend(sizes.map(|(width, height)| Resolution::Pixels { width, height }));
    if !resolutions.contains(&settings.resolution) {
        resolutions.push(settings.resolution);
    }
    egui::ComboBox::from_label("Game / output resolution")
        .selected_text(resolution_label(settings.resolution))
        .show_ui(ui, |ui| {
            for resolution in resolutions {
                ui.selectable_value(&mut settings.resolution, resolution, resolution_label(resolution));
            }
        });
    if let Resolution::Pixels { width, height } = &mut settings.resolution {
        ui.horizontal(|ui| {
            ui.label("Custom output size (pixels)");
            ui.add(egui::DragValue::new(width).range(160..=16384).prefix("W "));
            ui.add(egui::DragValue::new(height).range(160..=16384).prefix("H "));
        });
    }
    ui.small("Borderless uses the desktop size. Exclusive mode needs a supported monitor mode; unavailable choices use the existing window fallback.");
    resolution_summary(ui, lab);
    ui.separator();
    super::display::show(ui, lab.display, settings);
    ui.heading("Frame pacing");
    ui.checkbox(&mut settings.vsync, "VSync");
    ui.add_enabled_ui(!settings.vsync, |ui| {
        let mut limits: Vec<_> = ["unlocked", "30", "60", "90", "120", "144", "165", "240", "360"]
            .map(|v| v.parse().expect("frame limit"))
            .into();
        if !limits.contains(&settings.max_fps) {
            limits.push(settings.max_fps);
        }
        choice(ui, "Frame limit", &mut settings.max_fps, &limits);
    });
    choice(
        ui,
        "Performance overlay",
        &mut settings.show_metrics,
        &[
            crate::devtools::ShowMetrics::Off,
            crate::devtools::ShowMetrics::Basic,
            crate::devtools::ShowMetrics::Advanced,
        ],
    );
    ui.separator();
    let reflex_forced = settings.frame_generation.0 > 0;
    ui.add_enabled_ui(lab.latency.reflex_available && !reflex_forced, |ui| {
        let mut shown = if reflex_forced && settings.reflex == crate::settings::ReflexMode::Off {
            crate::settings::ReflexMode::On
        } else {
            settings.reflex
        };
        choice(ui, "NVIDIA Reflex", &mut shown, &crate::settings::ReflexMode::ALL);
        if !reflex_forced {
            settings.reflex = shown;
        }
    });
    let modes: Vec<_> = crate::settings::FrameGeneration::ALL
        .into_iter()
        .filter(|mode| mode.0 <= lab.latency.max_generated_frames)
        .collect();
    ui.add_enabled_ui(lab.latency.max_generated_frames > 0 && !settings.vsync, |ui| {
        choice(ui, "Frame generation", &mut settings.frame_generation, &modes);
    });
    ui.small("Frame generation requires VSync off and DLSS/FSR 3. HDR uses HDR10 output. Reflex On is enforced while generation is requested. Native DLSS quality uses DLAA.");
    ui.small(lab.latency.note);
    if lab.latency.generation_active {
        ui.small(format!("Frame generation active; last SDK sample: {} frames actually presented. Base FPS counts rendered frames; Presented FPS includes generated frames.", lab.latency.presented_frames));
    }
    ui.separator();
    ui.heading("Internal rendering & anti-aliasing");
    let offered = upscalers(lab.caps.as_ref());
    choice(ui, "Upscaler", &mut settings.upscaler, &offered);
    let effective = lab.caps.map(|c| settings.effective(&c)).unwrap_or(*settings);
    ui.add_enabled_ui(settings.upscaler.upscaler().is_temporal(), |ui| {
        choice(ui, "Upscale quality", &mut settings.upscale_quality, &UpscaleQuality::ALL);
    });
    ui.small("Upscale quality controls the internal 3D resolution; game output and UI keep the resolution above. Native means full-resolution rendering (DLAA with DLSS).");
    ui.add_enabled_ui(matches!(settings.upscaler, UpscaleMode::Dlss), |ui| {
        choice(
            ui,
            "DLSS upscaling model",
            &mut settings.appearance.dlss_model,
            &crate::settings::appearance::DlssModel::ALL,
        );
    });
    ui.small("Auto follows NVIDIA's default for each quality mode. NVIDIA app overrides may take precedence. Frame generation selects its own model.");
    if super::view::blackbox(lab, settings) {
        ray_reconstruction(ui, lab, settings);
    }
    ui.add_enabled_ui(!effective.upscaler.upscaler().is_temporal(), |ui| {
        let default_aa = super::profiles::defaults(settings).post_aa;
        super::controls::choice(
            ui,
            "Post-process anti-aliasing",
            &mut settings.post_aa,
            &[crate::settings::PostAa::Off, crate::settings::PostAa::Fxaa, crate::settings::PostAa::Smaa],
            default_aa,
        );
    });
    ui.add_enabled_ui(matches!(settings.upscaler, UpscaleMode::Bilinear | UpscaleMode::Fsr1), |ui| {
        let mut scale = settings.render_scale.percent();
        if ui.add(egui::Slider::new(&mut scale, 50..=200).text("Internal render scale %")).changed() {
            settings.render_scale = RenderScale::new(scale).expect("bounded scale");
        }
    });
    ui.add_enabled_ui(matches!(effective.upscaler, UpscaleMode::Fsr1 | UpscaleMode::Fsr3), |ui| {
        ui.add(egui::Slider::new(&mut settings.upscale_sharpness.0, 0..=100).text("Sharpening %"));
    });
    if !offered.contains(&settings.upscaler) {
        ui.colored_label(
            egui::Color32::YELLOW,
            format!("Requested {} is unavailable; running {}.", settings.upscaler, effective.upscaler),
        );
    }
    ui.small(
        "Temporal upscalers replace post-process AA. Unsupported stored requests remain available to save or replace.",
    );
}

/// What Ray Reconstruction still needs before it can run.
fn reconstruction_needs(lab: &GraphicsLab, settings: &Settings) -> Option<&'static str> {
    if !lab.stats.ray_reconstruction {
        return Some("Ray Reconstruction needs an RTX card and the DLSS files beside the game.");
    }
    if settings.upscaler != UpscaleMode::Dlss {
        return Some("Ray Reconstruction needs DLSS as the upscaler.");
    }
    if !lab.options.ray_sun_shadows {
        return Some("Ray Reconstruction needs Lighting > Hardware RT sun shadows.");
    }
    None
}

/// Ray Reconstruction beside the DLSS model it replaces, with the reason when it cannot run.
fn ray_reconstruction(ui: &mut egui::Ui, lab: &GraphicsLab, settings: &mut Settings) {
    let missing = reconstruction_needs(lab, settings);
    let chosen = &mut settings.appearance.ray_reconstruction;
    ui.add_enabled_ui(missing.is_none(), |ui| {
        ui.checkbox(&mut chosen.enabled, "DLSS Ray Reconstruction")
            .on_hover_text("Leaves the noise of the shadow rays in the image and lets DLSS remove it while it upscales, in place of the shadow filters. Costs more than normal DLSS.");
        ui.add_enabled_ui(chosen.enabled, |ui| {
            choice(ui, "Ray Reconstruction preset", &mut chosen.preset, &ReconstructionPreset::ALL);
            choice(ui, "Sun rays per pixel (Ray Reconstruction)", &mut chosen.rays, &[1, 2, 4, 8]);
        });
    });
    ui.small(missing.unwrap_or("Ray Reconstruction upscales with its own preset in place of the DLSS upscaling model. Auto follows NVIDIA's default."));
}

pub(super) fn upscalers(caps: Option<&blackbox_gfx::Capabilities>) -> Vec<UpscaleMode> {
    [
        UpscaleMode::Off,
        UpscaleMode::Bilinear,
        UpscaleMode::Fsr1,
        UpscaleMode::Fsr3,
        UpscaleMode::Fsr4,
        UpscaleMode::Dlss,
    ]
    .into_iter()
    .filter(|mode| *mode == UpscaleMode::Off || caps.is_some_and(|c| c.upscalers.contains(mode.upscaler())))
    .collect()
}

pub(super) fn reset(settings: &mut Settings) {
    let defaults = Settings::from(crate::settings::Partial::default());
    settings.window_mode = defaults.window_mode;
    settings.monitor = defaults.monitor;
    settings.resolution = defaults.resolution;
    settings.vsync = defaults.vsync;
    settings.max_fps = defaults.max_fps;
    settings.reflex = defaults.reflex;
    settings.frame_generation = defaults.frame_generation;
    settings.show_metrics = defaults.show_metrics;
    settings.upscaler = defaults.upscaler;
    settings.upscale_quality = defaults.upscale_quality;
    settings.appearance.dlss_model = defaults.appearance.dlss_model;
    settings.appearance.ray_reconstruction = defaults.appearance.ray_reconstruction;
    settings.render_scale = defaults.render_scale;
    settings.upscale_sharpness = defaults.upscale_sharpness;
    settings.post_aa = super::profiles::defaults(settings).post_aa;
}

fn resolution_label(resolution: Resolution) -> String {
    match resolution {
        Resolution::Native => "Desktop / monitor native".into(),
        value => value.to_string(),
    }
}
fn resolution_summary(ui: &mut egui::Ui, lab: &GraphicsLab) {
    let [ow, oh] = lab.output_size;
    let [rw, rh] = lab.render_size;
    if ow == 0 || oh == 0 {
        ui.small("Waiting for effective renderer dimensions…");
        return;
    }
    ui.group(|ui| {
        ui.strong(format!("Game output + UI: {ow} × {oh} pixels"));
        ui.label(format!(
            "Internal 3D render: {rw} × {rh} pixels ({:.1}% of output width)",
            rw as f32 / ow as f32 * 100.0
        ));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_reconstruction_names_what_is_missing_and_resets_with_video() {
        let mut settings = Settings::from(crate::settings::Partial::default());
        settings.upscaler = UpscaleMode::Off;
        let mut lab = GraphicsLab::default();
        assert!(reconstruction_needs(&lab, &settings).is_some_and(|text| text.contains("RTX card")));
        lab.stats.ray_reconstruction = true;
        assert!(reconstruction_needs(&lab, &settings).is_some_and(|text| text.contains("upscaler")));
        settings.upscaler = UpscaleMode::Dlss;
        assert!(reconstruction_needs(&lab, &settings).is_some_and(|text| text.contains("RT sun shadows")));
        lab.options.ray_sun_shadows = true;
        assert_eq!(reconstruction_needs(&lab, &settings), None);
        settings.appearance.ray_reconstruction.enabled = true;
        settings.appearance.ray_reconstruction.preset = ReconstructionPreset::D;
        reset(&mut settings);
        assert_eq!(settings.appearance.ray_reconstruction, Default::default());
    }

    #[test]
    fn moving_aa_to_video_keeps_look_reset_and_calibration_independent() {
        let mut settings = Settings::from(crate::settings::Partial::default());
        settings.post_aa = crate::settings::PostAa::Smaa;
        settings.appearance.display.ui_white_nits = 150.0;
        let mut lab = GraphicsLab { tab: super::super::profiles::Tab::Look, ..Default::default() };
        super::super::profiles::reset(&mut lab, &mut settings);
        assert_eq!(settings.post_aa, crate::settings::PostAa::Smaa);
        assert_eq!(settings.appearance.display.ui_white_nits, 150.0);
        lab.tab = super::super::profiles::Tab::Video;
        let expected_aa = super::super::profiles::defaults(&settings).post_aa;
        super::super::profiles::reset(&mut lab, &mut settings);
        assert_eq!(settings.post_aa, expected_aa);
        assert_eq!(settings.appearance.display.ui_white_nits, 150.0, "display has its own reset");
    }
    #[test]
    fn output_native_is_named_as_the_monitor_size() {
        assert_eq!(resolution_label(Resolution::Native), "Desktop / monitor native");
    }
}
