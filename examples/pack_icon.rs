use image::{DynamicImage, ImageFormat, imageops::FilterType};
use std::{env, fs, io::Cursor, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let source = image::open(crate_dir.join("assets/tacticpad-icon.png"))?.into_rgba8();
    let sizes = [16_u32, 24, 32, 48, 64, 128, 256];
    let mut png_images = Vec::new();

    for size in sizes {
        let resized = image::imageops::resize(&source, size, size, FilterType::Lanczos3);
        let mut png = Cursor::new(Vec::new());
        DynamicImage::ImageRgba8(resized).write_to(&mut png, ImageFormat::Png)?;
        png_images.push(png.into_inner());
    }

    let count = png_images.len() as u16;
    let mut icon = Vec::new();
    icon.extend_from_slice(&0_u16.to_le_bytes());
    icon.extend_from_slice(&1_u16.to_le_bytes());
    icon.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6 + png_images.len() * 16;
    for (size, png) in sizes.iter().zip(&png_images) {
        icon.push(if *size == 256 { 0 } else { *size as u8 });
        icon.push(if *size == 256 { 0 } else { *size as u8 });
        icon.push(0);
        icon.push(0);
        icon.extend_from_slice(&1_u16.to_le_bytes());
        icon.extend_from_slice(&32_u16.to_le_bytes());
        icon.extend_from_slice(&(png.len() as u32).to_le_bytes());
        icon.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += png.len();
    }
    for png in png_images {
        icon.extend_from_slice(&png);
    }

    fs::write(crate_dir.join("assets/tacticpad.ico"), icon)?;
    Ok(())
}
