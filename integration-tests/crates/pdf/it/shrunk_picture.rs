//! A bitmap shown smaller than its pixels is written with all of them: only a target that paints pixels halves it.

use std::io::Cursor;
use std::sync::Arc;

use diacraft_doc::{ForeignData, Media, RawAttrs};

use crate::support::*;

/// A drawing of 644 by 438 pixels with lanes, the picture of the renderer's test of a shrunk bitmap.
const DRAWING: &[u8] = include_bytes!("../../render/it/painting/picture/own.png");

#[test]
fn a_bitmap_shown_small_is_written_with_all_its_pixels() {
    let media = Media { part: Arc::from("/media/image1"), content_type: Arc::from("image/png"), bytes: Arc::from(DRAWING) };
    let data = ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]), picture: Some(Arc::new(media)), ..ForeignData::default() };
    // 644 pixels in 1 inch, 72 points: some 9 to 1.
    let shape = geometry_of(shape_at(1, 1.0, 1.0, 1.0, 0.68), rect_rows(1.0, 0.68)).cell("FillPattern", "0").cell("LinePattern", "0").foreign(data);
    let (_, seen) = export(&one_page(vec![shape]), &plain());
    assert_eq!(seen.pictures.len(), 1);
    let picture = &seen.pictures[0];
    assert_eq!((picture.width, picture.height), (644, 438));
    let mut reader = png::Decoder::new(Cursor::new(DRAWING)).read_info().expect("a PNG");
    let mut pixels = vec![0u8; reader.output_buffer_size().expect("a size")];
    reader.next_frame(&mut pixels).expect("pixels");
    let colors: Vec<u8> = pixels.as_chunks::<4>().0.iter().flat_map(|[r, g, b, _]| [*r, *g, *b]).collect();
    assert_eq!(picture.samples, colors);
}
