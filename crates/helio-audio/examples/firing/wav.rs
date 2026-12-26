use std::io::{self, BufWriter, Write};
use std::path::Path;

/// Writes stereo samples: 16-bit for listening, or 32-bit floating point for pressures.
pub fn write(path: &Path, samples: &[f32], rate: u32, float: bool) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let (format, bytes): (u16, u16) = if float { (3, 4) } else { (1, 2) };
    let data = samples.len() as u32 * u32::from(bytes);
    let mut file = BufWriter::new(std::fs::File::create(path)?);
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + data).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&format.to_le_bytes())?;
    file.write_all(&2u16.to_le_bytes())?;
    file.write_all(&rate.to_le_bytes())?;
    file.write_all(&(rate * 2 * u32::from(bytes)).to_le_bytes())?;
    file.write_all(&(2 * bytes).to_le_bytes())?;
    file.write_all(&(8 * bytes).to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&data.to_le_bytes())?;
    for sample in samples {
        if float {
            file.write_all(&sample.to_le_bytes())?;
        } else {
            file.write_all(&((sample * 32_767.0).round() as i16).to_le_bytes())?;
        }
    }
    file.flush()
}
