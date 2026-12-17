use super::{
    Model,
    vehicle_lighting::{Daytime, Optics},
};

pub(super) fn show(ui: &mut egui::Ui, model: &mut Model) {
    let car = model.applied.car.as_str();
    if car.is_empty() {
        return;
    }
    ui.collapsing("Vehicle lighting", |ui| {
        let key = ui.id().with(("headlamp draft", car));
        let saved = model.lighting.resolve(car);
        let mut draft = ui.data_mut(|d| d.get_temp::<Optics>(key)).unwrap_or(saved);
        let label = match draft {
            v if v == Optics::factory(car) => "Model default",
            Optics::HALOGEN => "Halogen",
            Optics::PROJECTOR => "Projector",
            Optics::CLASSIC => "Classic",
            _ => "Custom",
        };
        egui::ComboBox::from_label("Lamp preset").selected_text(label).show_ui(ui, |ui| {
            for (name, value) in [
                ("Model default", Optics::factory(car)),
                ("Halogen", Optics::HALOGEN),
                ("Projector", Optics::PROJECTOR),
                ("Classic", Optics::CLASSIC),
            ] {
                ui.selectable_value(&mut draft, value, name);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Daytime lamps");
            for (name, mode) in [("Separate", Daytime::Separate), ("Dimmed", Daytime::Dimmed), ("Off", Daytime::Off)] {
                ui.selectable_value(&mut draft.daytime, mode, name);
            }
        });
        if draft.daytime == Daytime::Separate {
            ui.small("Uses dedicated lamp markers where fitted. Other cars use the main housing.");
        }
        ui.add(egui::Slider::new(&mut draft.white, 0.0..=1.0).text("White tone · warm to cool"));
        ui.add(egui::Slider::new(&mut draft.brightness, 0.5..=1.5).text("Low-beam brightness"));
        ui.add(egui::Slider::new(&mut draft.spread, 32.0..=62.0).suffix("°").text("Beam spread"));
        ui.add(egui::Slider::new(&mut draft.reach, 28.0..=75.0).suffix(" m").text("Beam reach"));
        let action = ui
            .horizontal_wrapped(|ui| {
                if ui.add_enabled(draft != saved, egui::Button::new("Apply lighting")).clicked() {
                    return Some(Some(draft));
                }
                ui.button("Reset lighting to model default").clicked().then_some(None)
            })
            .inner;
        ui.data_mut(|d| d.insert_temp(key, draft));
        if let Some(value) = action {
            match model.lighting.save(car, value.filter(|p| *p != Optics::factory(car))) {
                Ok(()) => {
                    ui.data_mut(|d| d.remove::<Optics>(key));
                }
                Err(e) => {
                    model.message = Some(Err(e.to_string()));
                }
            }
        }
    });
}
