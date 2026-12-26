use std::io::Cursor;

use family_tablet_model::FaceFrame;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageError, ImageReader, Limits};
use thiserror::Error;

/// Enough for a tablet's screen.
const MAX_WIDTH: u32 = 1920;
const MAX_HEIGHT: u32 = 1200;
/// Enough for a face that is a small part of the photo.
const MAX_WHOLE_SIDE: u32 = 2400;
/// The side of a contact's face, which is square.
const FACE_SIDE: u32 = 400;
const JPEG_QUALITY: u8 = 85;
/// More than phones take by default. A small file can claim a size that fills the memory.
const MAX_PIXELS: u64 = 64_000_000;
const MAX_MEMORY_BYTES: u64 = 512 << 20;

#[derive(Debug, Error)]
pub enum PhotoError {
    #[error("the photo cannot be read: {0}")]
    Unreadable(#[from] ImageError),
    #[error("the photo has too many pixels")]
    TooManyPixels,
}

/// Makes a JPEG that fits the screen, upright, and without the place and date the file may hold.
pub fn convert(file: &[u8]) -> Result<Vec<u8>, PhotoError> {
    fit(file, MAX_WIDTH, MAX_HEIGHT)
}

/// Makes the photo that a contact's face comes from, as `convert` does.
pub fn whole_photo(file: &[u8]) -> Result<Vec<u8>, PhotoError> {
    fit(file, MAX_WHOLE_SIDE, MAX_WHOLE_SIDE)
}

/// Makes a contact's face from this part of the photo.
pub fn face(file: &[u8], frame: FaceFrame) -> Result<Vec<u8>, PhotoError> {
    let image = read(file)?;
    let (width, height) = (image.width(), image.height());
    let side = width.min(height) * u32::from(FaceFrame::MIN_ZOOM) / u32::from(frame.zoom());
    let side = side.max(1);
    let offset =
        |room: u32, position: u16| room * u32::from(position) / u32::from(FaceFrame::MAX_POSITION);
    let left = offset(width.saturating_sub(side), frame.left());
    let top = offset(height.saturating_sub(side), frame.top());
    let square = image.crop_imm(left, top, side, side);
    write(square.resize_exact(FACE_SIDE, FACE_SIDE, FilterType::CatmullRom))
}

fn fit(file: &[u8], max_width: u32, max_height: u32) -> Result<Vec<u8>, PhotoError> {
    let mut image = read(file)?;
    if image.width() > max_width || image.height() > max_height {
        image = image.resize(max_width, max_height, FilterType::CatmullRom);
    }
    write(image)
}

fn read(file: &[u8]) -> Result<DynamicImage, PhotoError> {
    let mut reader = ImageReader::new(Cursor::new(file))
        .with_guessed_format()
        .map_err(ImageError::from)?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_MEMORY_BYTES);
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(PhotoError::TooManyPixels);
    }

    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok(image)
}

fn write(image: DynamicImage) -> Result<Vec<u8>, PhotoError> {
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY).encode_image(&image.into_rgb8())?;
    Ok(jpeg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgb, RgbImage};

    /// The start of an EXIF block whose only entry says to turn the photo a quarter right.
    const TURN_RIGHT: &[u8] =
        b"Exif\0\0MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";

    /// Red on the left half and blue on the right.
    fn image(width: u32, height: u32) -> RgbImage {
        RgbImage::from_fn(width, height, |x, _| {
            if x < width / 2 {
                Rgb([255, 0, 0])
            } else {
                Rgb([0, 0, 255])
            }
        })
    }

    fn encoded(image: &RgbImage, format: ImageFormat) -> Vec<u8> {
        let mut file = Cursor::new(Vec::new());
        image.write_to(&mut file, format).unwrap();
        file.into_inner()
    }

    #[test]
    fn a_large_photo_is_made_to_fit() {
        let file = encoded(&image(4000, 1000), ImageFormat::Png);
        let photo = image::load_from_memory(&convert(&file).unwrap()).unwrap();
        assert_eq!((photo.width(), photo.height()), (1920, 480));
    }

    #[test]
    fn a_small_photo_keeps_its_size() {
        for format in [ImageFormat::Jpeg, ImageFormat::Png, ImageFormat::WebP] {
            let file = encoded(&image(40, 20), format);
            let photo = image::load_from_memory(&convert(&file).unwrap()).unwrap();
            assert_eq!((photo.width(), photo.height()), (40, 20), "{format:?}");
        }
    }

    #[test]
    fn a_turned_photo_is_put_upright_and_loses_its_metadata() {
        let plain = encoded(&image(64, 32), ImageFormat::Jpeg);
        let (start, rest) = plain.split_at(2);
        let length = u16::try_from(TURN_RIGHT.len() + 2).unwrap().to_be_bytes();
        let file = [start, &[0xff, 0xe1], &length, TURN_RIGHT, rest].concat();

        let jpeg = convert(&file).unwrap();
        assert!(!jpeg.windows(4).any(|bytes| bytes == b"Exif"));
        let photo = image::load_from_memory(&jpeg).unwrap().into_rgb8();
        assert_eq!(photo.dimensions(), (32, 64));
        let top = photo.get_pixel(16, 8);
        assert!(top.0[0] > 200 && top.0[2] < 60, "the left is now the top");
    }

    #[test]
    fn a_face_is_the_chosen_square() {
        let is_red = |pixel: &Rgb<u8>| pixel.0[0] > 200 && pixel.0[2] < 60;
        let wide = image(800, 200);
        let tall = image::imageops::rotate90(&image(800, 200));
        let of = |photo: &RgbImage, left, top, zoom| {
            let frame = FaceFrame::try_new(left, top, zoom).unwrap();
            let jpeg = face(&encoded(photo, ImageFormat::Png), frame).unwrap();
            let face = image::load_from_memory(&jpeg).unwrap().into_rgb8();
            assert_eq!(face.dimensions(), (400, 400));
            face
        };

        let middle = of(&wide, 500, 500, 100);
        assert!(is_red(middle.get_pixel(180, 200)) && !is_red(middle.get_pixel(220, 200)));
        // From 360 to 560, then from 420 to 520.
        assert!(is_red(of(&wide, 600, 0, 100).get_pixel(5, 200)));
        assert!(!is_red(of(&wide, 600, 0, 200).get_pixel(5, 200)));
        for (position, red) in [(0, true), (1000, false)] {
            for zoom in [100, 300] {
                let (side, end) = (
                    of(&wide, position, 500, zoom),
                    of(&tall, 500, position, zoom),
                );
                for (x, y) in [(5, 5), (395, 395)] {
                    assert_eq!(is_red(side.get_pixel(x, y)), red, "{position} {zoom}");
                    assert_eq!(is_red(end.get_pixel(x, y)), red, "{position} {zoom}");
                }
            }
        }
    }

    #[test]
    fn a_tiny_photo_still_gives_a_face() {
        let file = encoded(&image(2, 1), ImageFormat::Png);
        let frame = FaceFrame::try_new(1000, 1000, FaceFrame::MAX_ZOOM).unwrap();
        let face = image::load_from_memory(&face(&file, frame).unwrap()).unwrap();
        let pixel = *face.into_rgb8().get_pixel(200, 200);
        assert!(pixel.0[2] > 200, "it is the blue pixel: {pixel:?}");
    }

    #[test]
    fn a_whole_photo_has_room_for_a_small_face() {
        let file = encoded(&image(3000, 4000), ImageFormat::Jpeg);
        let photo = image::load_from_memory(&whole_photo(&file).unwrap()).unwrap();
        assert_eq!((photo.width(), photo.height()), (1800, 2400));
    }

    #[test]
    fn other_files_are_refused() {
        assert!(convert(b"").is_err());
        assert!(convert(b"<svg xmlns='http://www.w3.org/2000/svg'/>").is_err());
        let cut = encoded(&image(400, 200), ImageFormat::Png);
        assert!(convert(cut.get(..200).unwrap()).is_err());
    }
}
