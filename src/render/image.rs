//! Image loading and PNG encoding for the 64x64 display.

use anyhow::{Context, Result};
use png::{BitDepth, ColorType, Encoder};

pub const SCREEN_SIZE: usize = 64;

pub fn encode_png(rgb: &[u8], width: usize, height: usize) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut encoder = Encoder::new(&mut out, width as u32, height as u32);
        encoder.set_color(ColorType::Rgb);
        encoder.set_depth(BitDepth::Eight);
        let mut writer = encoder.write_header().context("writing PNG header")?;
        writer.write_image_data(rgb).context("writing PNG data")?;
        writer.finish().context("finishing PNG")?;
    }
    Ok(out)
}
