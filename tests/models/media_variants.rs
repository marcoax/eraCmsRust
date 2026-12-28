use std::io::Cursor;

use app::config::media::{ADMIN, MEDIUM};
use app::models::render_variant;
use image::{DynamicImage, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};

fn png(image: impl Into<DynamicImage>) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image.into().write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn decoded(jpeg: &[u8]) -> RgbImage {
    let image = image::load_from_memory(jpeg).unwrap();
    assert_eq!(image::guess_format(jpeg).unwrap(), ImageFormat::Jpeg);
    image.into_rgb8()
}

fn close_to(pixel: &Rgb<u8>, expected: [u8; 3]) -> bool {
    pixel.0.iter().zip(expected).all(|(got, want)| got.abs_diff(want) <= 12)
}

#[test]
fn the_admin_thumbnail_covers_100_by_100() {
    let variant = decoded(&render_variant(&png(RgbImage::new(640, 480)), ADMIN).unwrap());

    assert_eq!(variant.dimensions(), (100, 100));
}

#[test]
fn the_admin_thumbnail_keeps_the_centre_of_a_wide_image() {
    let stripes = RgbImage::from_fn(300, 100, |x, _| match x {
        0..100 => Rgb([255, 0, 0]),
        100..200 => Rgb([0, 255, 0]),
        _ => Rgb([0, 0, 255]),
    });

    let variant = decoded(&render_variant(&png(stripes), ADMIN).unwrap());

    assert_eq!(variant.dimensions(), (100, 100));
    for (x, y) in [(5, 5), (94, 94), (50, 50)] {
        assert!(close_to(variant.get_pixel(x, y), [0, 255, 0]), "pixel {x},{y}");
    }
}

#[test]
fn the_medium_image_is_1024_wide_in_proportion() {
    let variant = decoded(&render_variant(&png(RgbImage::new(2048, 1000)), MEDIUM).unwrap());

    assert_eq!(variant.dimensions(), (1024, 500));
}

#[test]
fn a_small_image_is_never_enlarged() {
    let medium = decoded(&render_variant(&png(RgbImage::new(800, 600)), MEDIUM).unwrap());
    let thumbnail = decoded(&render_variant(&png(RgbImage::new(60, 40)), ADMIN).unwrap());
    let narrow = decoded(&render_variant(&png(RgbImage::new(50, 300)), ADMIN).unwrap());

    assert_eq!(medium.dimensions(), (800, 600));
    assert_eq!(thumbnail.dimensions(), (60, 40));
    assert_eq!(narrow.dimensions(), (50, 100));
}

#[test]
fn transparency_turns_white() {
    let transparent = RgbaImage::from_pixel(200, 200, Rgba([0, 0, 0, 0]));

    let variant = decoded(&render_variant(&png(transparent), ADMIN).unwrap());

    assert!(variant.pixels().all(|pixel| close_to(pixel, [255, 255, 255])));
}

#[test]
fn a_gif_gives_its_first_frame() {
    let mut gif = Cursor::new(Vec::new());
    {
        let mut encoder = image::codecs::gif::GifEncoder::new(&mut gif);
        for colour in [[255, 0, 0, 255], [0, 0, 255, 255]] {
            let frame = image::Frame::new(RgbaImage::from_pixel(40, 40, Rgba(colour)));
            encoder.encode_frame(frame).unwrap();
        }
    }

    let variant = decoded(&render_variant(gif.get_ref(), ADMIN).unwrap());

    assert!(close_to(variant.get_pixel(20, 20), [255, 0, 0]));
}

#[test]
fn a_file_that_is_no_image_is_refused() {
    assert!(render_variant(b"no picture", ADMIN).is_err());
}
