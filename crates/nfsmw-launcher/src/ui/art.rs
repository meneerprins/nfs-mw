//! The picture behind everything, and the window's icon. Where the picture comes from is in `assets/launcher/README.md`.

use eframe::egui::{Color32, ColorImage};

const BACKGROUND: &[u8] = include_bytes!("../../../../assets/launcher/background.jpg");

/// Unpack the picture. Without it the window is plain dark.
pub fn draw() -> ColorImage {
    let Ok(picture) = image::load_from_memory(BACKGROUND) else {
        return ColorImage::filled([1, 1], Color32::BLACK);
    };
    let picture = picture.to_rgb8();
    let size = [picture.width() as usize, picture.height() as usize];
    ColorImage::from_rgb(size, picture.as_raw())
}

/// The window's icon: an amber slash over dark ink.
pub fn icon() -> eframe::egui::IconData {
    const SIZE: usize = 128;
    let mut rgba = Vec::with_capacity(SIZE * SIZE * 4);
    for index in 0..SIZE * SIZE {
        let (x, y) = ((index % SIZE) as f32 / SIZE as f32, (index / SIZE) as f32 / SIZE as f32);
        let lean = x + (y - 0.5) * 0.42;
        let inside = (0.06..0.94).contains(&x) && (0.06..0.94).contains(&y);
        let bar = (0.18..0.82).contains(&y) && ((0.30..0.42).contains(&lean) || (0.48..0.74).contains(&lean));
        let colour = match (inside, bar) {
            (false, _) => [0, 0, 0, 0],
            (true, true) => [0xFF, (0xB2 as f32 - 56.0 * lean) as u8, 0x1E, 0xFF],
            (true, false) => [0x0B, 0x0F, 0x15, 0xFF],
        };
        rgba.extend(colour);
    }
    eframe::egui::IconData { rgba, width: SIZE as u32, height: SIZE as u32 }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_picture_unpacks() {
        assert_eq!(super::draw().size, [1920, 1080]);
    }
}
