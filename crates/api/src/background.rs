/*
 ** EPITECH PROJECT, 2026
 ** background.rs
 ** File description:
 ** map background images - validation and fog masking (no database access)
 */

use std::io::Cursor;

use image::{
    ImageFormat, ImageReader, Limits, Rgb, RgbImage,
    codecs::png::{CompressionType, FilterType, PngEncoder},
};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::{fog::Fog, grid::Point};

pub const MAX_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_SIDE: u32 = 4096;
const MAX_ALLOC: u64 = 256 * 1024 * 1024;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum BackgroundError {
    #[error("The file is not a PNG or JPEG image")]
    UnsupportedFormat,
    #[error("The image must be at most {MAX_SIDE} x {MAX_SIDE} pixels")]
    TooLarge,
    #[error("The image cannot be read")]
    Corrupted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Info {
    pub content_type: &'static str,
    pub width: u32,
    pub height: u32,
}

fn limits() -> Limits {
    let mut limits = Limits::default();

    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_ALLOC);
    limits
}

fn reader(bytes: &[u8]) -> Result<ImageReader<Cursor<&[u8]>>, BackgroundError> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| BackgroundError::Corrupted)?;

    reader.limits(limits());
    Ok(reader)
}

pub fn inspect(bytes: &[u8]) -> Result<Info, BackgroundError> {
    let content_type = match reader(bytes)?.format() {
        Some(ImageFormat::Png) => "image/png",
        Some(ImageFormat::Jpeg) => "image/jpeg",
        _ => return Err(BackgroundError::UnsupportedFormat),
    };
    let image = reader(bytes)?.decode().map_err(|err| match err {
        image::ImageError::Limits(_) => BackgroundError::TooLarge,
        _ => BackgroundError::Corrupted,
    })?;

    Ok(Info {
        content_type,
        width: image.width(),
        height: image.height(),
    })
}

pub fn mask(bytes: &[u8], fog: &Fog) -> Result<Vec<u8>, BackgroundError> {
    let mut image: RgbImage = reader(bytes)?
        .decode()
        .map_err(|_| BackgroundError::Corrupted)?
        .to_rgb8();
    let (width, height) = (u64::from(image.width()), u64::from(image.height()));
    let (cols, rows) = (fog.width() as u64, fog.height() as u64);

    for cy in 0..rows {
        let (y0, y1) = (cy * height / rows, (cy + 1) * height / rows);

        for cx in 0..cols {
            let point = Point {
                x: cx as i32,
                y: cy as i32,
            };

            if fog.is_revealed(point) {
                continue;
            }
            let (x0, x1) = (cx * width / cols, (cx + 1) * width / cols);

            for y in y0..y1 {
                for x in x0..x1 {
                    image.put_pixel(x as u32, y as u32, Rgb([0, 0, 0]));
                }
            }
        }
    }
    let mut out = Vec::new();

    image
        .write_with_encoder(PngEncoder::new_with_quality(
            &mut out,
            CompressionType::Fast,
            FilterType::NoFilter,
        ))
        .map_err(|_| BackgroundError::Corrupted)?;
    Ok(out)
}

#[must_use]
pub fn fog_version(fog: &Fog) -> String {
    let mut hash = Sha256::new();

    for run in fog.runs() {
        hash.update(run.y.to_le_bytes());
        hash.update(run.x1.to_le_bytes());
        hash.update(run.x2.to_le_bytes());
    }
    hash.finalize()[..6]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[must_use]
pub fn route(campaign_id: uuid::Uuid, map_id: uuid::Uuid) -> String {
    format!("/campaigns/{campaign_id}/maps/{map_id}/background")
}

#[must_use]
pub fn player_url(stored: Option<&str>, version: Option<&str>) -> Option<String> {
    let path = stored.filter(|url| url.starts_with('/'))?;

    Some(match version {
        Some(version) => format!("{path}?v={version}"),
        None => path.to_string(),
    })
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let image = RgbImage::from_pixel(width, height, Rgb([200, 10, 10]));
        let mut out = Vec::new();

        image.write_with_encoder(PngEncoder::new(&mut out)).unwrap();
        out
    }

    fn pixel(bytes: &[u8], x: u32, y: u32) -> [u8; 3] {
        image::load_from_memory(bytes)
            .unwrap()
            .to_rgb8()
            .get_pixel(x, y)
            .0
    }

    #[test]
    fn test_inspect_reads_the_format_and_the_size() {
        let info = inspect(&png(40, 20)).unwrap();

        assert_eq!(info.content_type, "image/png");
        assert_eq!((info.width, info.height), (40, 20));
    }

    #[test]
    fn test_inspect_refuses_what_is_not_an_image() {
        assert_eq!(inspect(b"hello"), Err(BackgroundError::UnsupportedFormat));
        assert_eq!(
            inspect(b"<svg></svg>"),
            Err(BackgroundError::UnsupportedFormat)
        );
        assert_eq!(inspect(&[]), Err(BackgroundError::UnsupportedFormat));
    }

    #[test]
    fn test_inspect_refuses_a_truncated_image() {
        let bytes = png(40, 20);

        assert_eq!(
            inspect(&bytes[..bytes.len() / 2]),
            Err(BackgroundError::Corrupted)
        );
    }

    #[test]
    fn test_inspect_refuses_a_huge_image() {
        assert_eq!(
            inspect(&png(MAX_SIDE + 1, 1)),
            Err(BackgroundError::TooLarge)
        );
    }

    #[test]
    fn test_mask_blacks_out_only_the_hidden_cells() {
        let mut fog = Fog::new(2, 2).unwrap();

        fog.reveal_cell(Point { x: 0, y: 0 }).unwrap();
        let masked = mask(&png(20, 20), &fog).unwrap();

        assert_eq!(pixel(&masked, 5, 5), [200, 10, 10]);
        assert_eq!(pixel(&masked, 15, 5), [0, 0, 0]);
        assert_eq!(pixel(&masked, 5, 15), [0, 0, 0]);
        assert_eq!(pixel(&masked, 15, 15), [0, 0, 0]);
    }

    #[test]
    fn test_mask_of_a_hidden_map_is_entirely_black() {
        let masked = mask(&png(30, 17), &Fog::new(7, 3).unwrap()).unwrap();
        let image = image::load_from_memory(&masked).unwrap().to_rgb8();

        assert!(image.pixels().all(|p| p.0 == [0, 0, 0]));
    }

    #[test]
    fn test_mask_keeps_every_pixel_of_a_revealed_map_when_cells_do_not_divide_the_image() {
        let mut fog = Fog::new(7, 3).unwrap();

        fog.reveal_all();
        let masked = mask(&png(30, 17), &fog).unwrap();
        let image = image::load_from_memory(&masked).unwrap().to_rgb8();

        assert!(image.pixels().all(|p| p.0 == [200, 10, 10]));
    }

    #[test]
    fn test_fog_version_changes_with_the_fog() {
        let mut fog = Fog::new(4, 4).unwrap();
        let hidden = fog_version(&fog);

        fog.reveal_cell(Point { x: 1, y: 1 }).unwrap();

        assert_ne!(fog_version(&fog), hidden);
        assert_eq!(fog_version(&fog), fog_version(&fog.clone()));
    }

    #[test]
    fn test_player_url_never_gives_an_external_url() {
        let id = uuid::Uuid::nil();
        let own = route(id, id);

        assert_eq!(
            player_url(Some("https://example.com/map.png"), Some("ab")),
            None
        );
        assert_eq!(player_url(None, Some("ab")), None);
        assert_eq!(
            player_url(Some(&own), Some("ab")),
            Some(format!("{own}?v=ab"))
        );
        assert_eq!(player_url(Some(&own), None), Some(own));
    }
}
