//! How many pixels the picture has inside, before it is fitted to the window.

/// Lines of the picture that the player can choose from.
pub const HEIGHTS: [u32; 5] = [720, 900, 1080, 1440, 2160];
/// The choice to start with.
pub const USUAL_HEIGHT: usize = 2;

/// As many pixels as a 16:9 picture of this height, in the window's shape, and never more than the
/// window has.
pub fn fitted(height: u32, window: [u32; 2]) -> [u32; 2] {
    let [w, h] = window.map(|v| v.max(8) as f32);
    let pixels = (height * height) as f32 * 16.0 / 9.0;
    let scale = (pixels / (w * h)).sqrt().min(1.0);
    [w * scale, h * scale].map(|v| ((v / 8.0).round() as u32 * 8).max(8))
}

#[cfg(test)]
mod tests {
    use super::fitted;

    #[test]
    fn the_picture_has_the_shape_of_the_window() {
        assert_eq!(fitted(1080, [3840, 2160]), [1920, 1080]);
        assert_eq!(fitted(1080, [1600, 900]), [1600, 904]);
        let [w, h] = fitted(1080, [3440, 1440]);
        assert!((w as f32 / h as f32 - 3440.0 / 1440.0).abs() < 0.02);
        assert!((w * h).abs_diff(1920 * 1080) < 30_000);
    }
}
