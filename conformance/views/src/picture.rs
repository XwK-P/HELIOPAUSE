//! A picture as the screen shows it, 8 bits for each color, and its file.

use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

use helio_math::pow;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub pixels: Vec<[u8; 3]>,
}

impl Picture {
    pub fn height(&self) -> usize {
        self.pixels.len() / self.width
    }

    /// From light, 1 for the screen's white.
    pub fn of_light(width: usize, light: &[[f32; 4]]) -> Picture {
        Picture { width, pixels: light.iter().map(|p| [p[0], p[1], p[2]].map(code)).collect() }
    }

    /// The part of the size `size` whose corner is at `from`.
    pub fn part(&self, from: [usize; 2], size: [usize; 2]) -> Picture {
        let rows = self.pixels.chunks_exact(self.width).skip(from[1]).take(size[1]);
        Picture { width: size[0], pixels: rows.flat_map(|row| row[from[0]..from[0] + size[0]].to_vec()).collect() }
    }

    /// How many pixels differ from another picture's. One of another size differs everywhere.
    pub fn differing(&self, other: &Picture) -> usize {
        if (self.width, self.pixels.len()) != (other.width, other.pixels.len()) {
            return self.pixels.len().max(other.pixels.len());
        }
        self.pixels.iter().zip(&other.pixels).filter(|(a, b)| a != b).count()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let failed = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let file = BufWriter::new(File::create(path).map_err(|e| failed(&e))?);
        let mut encoder = png::Encoder::new(file, self.width as u32, self.height() as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        encoder.set_compression(png::Compression::High);
        let mut writer = encoder.write_header().map_err(|e| failed(&e))?;
        writer.write_image_data(self.pixels.as_flattened()).map_err(|e| failed(&e))
    }

    pub fn load(path: &Path) -> Result<Picture, String> {
        let failed = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let file = BufReader::new(File::open(path).map_err(|e| failed(&e))?);
        let mut reader = png::Decoder::new(file).read_info().map_err(|e| failed(&e))?;
        let mut bytes = vec![0; reader.output_buffer_size().ok_or_else(|| failed(&"too large"))?];
        let info = reader.next_frame(&mut bytes).map_err(|e| failed(&e))?;
        if (info.color_type, info.bit_depth) != (png::ColorType::Rgb, png::BitDepth::Eight) {
            return Err(failed(&"not a picture that we saved"));
        }
        Ok(Picture { width: info.width as usize, pixels: bytes.as_chunks::<3>().0.to_vec() })
    }
}

/// The screen's code for an amount of light (IEC 61966-2-1).
fn code(light: f32) -> u8 {
    let light = f64::from(light);
    let share = if light < 0.003_130_8 { light * 12.92 } else { 1.055 * pow(light, 1.0 / 2.4) - 0.055 };
    (share * 255.0 + 0.5) as u8
}

/// The light of a code, 0 to 1.
pub fn light(code: u8) -> f64 {
    let share = f64::from(code) / 255.0;
    if share <= 0.040_45 { share / 12.92 } else { pow((share + 0.055) / 1.055, 2.4) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_comes_back() {
        for c in 0..=255 {
            assert_eq!(code(light(c) as f32), c);
        }
        assert_eq!([-1.0, f32::NAN, 7.0].map(code), [0, 0, 255]);
    }

    #[test]
    fn a_file_keeps_every_pixel() {
        let picture = Picture { width: 7, pixels: (0..70).map(|i| [i, 255 - i, i * 3]).collect() };
        let path = std::env::temp_dir().join(format!("heliopause-picture-{}.png", std::process::id()));
        picture.save(&path).unwrap();
        assert_eq!(Picture::load(&path), Ok(picture.clone()));
        std::fs::remove_file(path).unwrap();
        assert_eq!(picture.part([2, 3], [4, 5]).pixels[4], picture.pixels[4 * 7 + 2]);
    }
}
