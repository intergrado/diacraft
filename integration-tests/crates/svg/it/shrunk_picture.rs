//! A bitmap shown smaller than its pixels is written with all of them: only a target that paints pixels halves it.

use std::io::Cursor;
use std::sync::Arc;

use diacraft_doc::{ForeignData, Media, RawAttrs};
use diacraft_svg::SvgOptions;

use crate::support::*;

/// A drawing of 644 by 438 pixels with lanes, the picture of the renderer's test of a shrunk bitmap.
const DRAWING: &[u8] = include_bytes!("../../render/it/painting/picture/own.png");

fn rgba_of(png: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(Cursor::new(png)).read_info().expect("a PNG");
    let mut pixels = vec![0u8; reader.output_buffer_size().expect("a size")];
    let info = reader.next_frame(&mut pixels).expect("pixels");
    (info.width, info.height, pixels)
}

fn unbase64(text: &str) -> Vec<u8> {
    let value = |c: char| "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".find(c);
    let chars: Vec<char> = text.chars().filter(|c| *c != '=').collect();
    chars
        .chunks(4)
        .flat_map(|chunk| {
            let n: Vec<u32> = chunk.iter().map(|c| value(*c).expect("a base64 digit") as u32).collect();
            let all = n.iter().enumerate().fold(0u32, |all, (i, v)| all | v << (18 - 6 * i));
            all.to_be_bytes()[1..n.len()].to_vec()
        })
        .collect()
}

#[test]
fn a_bitmap_shown_small_is_written_with_all_its_pixels() {
    let media = Media { part: Arc::from("/media/image1"), content_type: Arc::from("image/png"), bytes: Arc::from(DRAWING) };
    let data = ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]), picture: Some(Arc::new(media)), ..ForeignData::default() };
    // 644 pixels in 1 inch: at 96 to the inch some 6.7 to 1.
    let shape = geometry_of(shape_at(1, 1.0, 1.0, 1.0, 0.68), rect_rows(1.0, 0.68)).cell("FillPattern", "0").cell("LinePattern", "0").foreign(data);
    let (_, root) = export(&one_page(vec![shape]), &SvgOptions::default());
    let images = named(&root, "image");
    assert_eq!(images.len(), 1);
    assert_eq!((attr(images[0], "width"), attr(images[0], "height")), ("644", "438"));
    let href = images[0].attr("xlink:href").or_else(|| images[0].attr_local("href")).expect("a reference to the picture");
    let written = rgba_of(&unbase64(href.strip_prefix("data:image/png;base64,").expect("a PNG in a data URI")));
    assert_eq!(written, rgba_of(DRAWING));
}
