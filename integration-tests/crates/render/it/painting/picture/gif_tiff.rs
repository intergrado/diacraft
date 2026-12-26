//! GIF and TIFF pictures are drawn: the first frame of a GIF on a clear canvas of its screen, the first page of a TIFF. Files are
//! made in code and read by pixel.

use std::borrow::Cow;
use std::io::Cursor;

use diacraft_doc::Document;
use diacraft_render::SkipKind;
use tiff::encoder::{Compression, TiffEncoder, colortype};

use crate::painting::picture::pictures::{foreign, picture};
use crate::support::meta_build::{c, emf, end_plus, f32s, hp_flags, i32s, p, u32s};
use crate::support::*;

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const GREEN: [u8; 3] = [0, 255, 0];
const WHITE: [u8; 3] = [255, 255, 255];
/// Red, blue, green and white: the colours a test's GIF has, by index.
const PALETTE: [[u8; 3]; 4] = [RED, BLUE, GREEN, WHITE];

/// One frame of a GIF: its place and size, its pixels as palette indices (the rows in the order the file stores them), the clear index and whether the rows are interlaced.
struct Part {
    left: u16,
    top: u16,
    width: u16,
    height: u16,
    indices: Vec<u8>,
    clear: Option<u8>,
    interlaced: bool,
}

impl Part {
    fn whole(width: u16, height: u16, index: impl Fn(u16, u16) -> u8) -> Part {
        let indices = (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).map(|(x, y)| index(x, y)).collect();
        Part { left: 0, top: 0, width, height, indices, clear: None, interlaced: false }
    }
}

fn gif_of(width: u16, height: u16, parts: &[Part]) -> Vec<u8> {
    let palette: Vec<u8> = PALETTE.concat();
    let mut out = Vec::new();
    {
        let mut encoder = gif::Encoder::new(&mut out, width, height, &palette).expect("a screen");
        for part in parts {
            let frame = gif::Frame {
                left: part.left,
                top: part.top,
                width: part.width,
                height: part.height,
                transparent: part.clear,
                interlaced: part.interlaced,
                buffer: Cow::Borrowed(&part.indices),
                ..gif::Frame::default()
            };
            encoder.write_frame(&frame).expect("a frame");
        }
    }
    out
}

/// The picture in a box of 2 by 2 inches at (1, 1) of a page of 4 by 4.
fn doc_of(kind: &str, content_type: &str, bytes: Vec<u8>) -> Document {
    one_page(vec![picture(1.0, 1.0, 2.0, 2.0, foreign(kind, content_type, bytes))])
}

fn gif_drawn(bytes: Vec<u8>) -> Pic {
    draw(&doc_of("Bitmap", "image/gif", bytes))
}

fn tiff_drawn(bytes: Vec<u8>) -> Pic {
    draw(&doc_of("Bitmap", "image/tiff", bytes))
}

/// Whether the four quarters of the picture have the colours given: top left, top right, bottom left, bottom right.
fn quarters(pic: &Pic, want: [[u8; 3]; 4]) -> bool {
    let places = [(1.5, 2.5), (2.5, 2.5), (1.5, 1.5), (2.5, 1.5)];
    places.iter().zip(want).all(|(&(x, y), [r, g, b])| pic.is(x, y, (r, g, b), 12))
}

/// A 4 by 4 image of four blocks, by the index of each.
fn blocks(x: u16, y: u16) -> u8 {
    u8::from(x >= 2) + 2 * u8::from(y >= 2)
}

#[test]
fn a_gif_is_drawn_with_its_first_row_at_the_top() {
    let pic = gif_drawn(gif_of(4, 4, &[Part::whole(4, 4, blocks)]));
    assert!(quarters(&pic, PALETTE), "{:?}", pic.r.skipped);
    assert!(pic.r.skipped.is_empty(), "{:?}", pic.r.skipped);
}

#[test]
fn the_transparent_index_of_a_gif_lets_the_page_show() {
    let part = Part { clear: Some(1), ..Part::whole(4, 4, blocks) };
    let yellow = geometry_of(shape_at(2, 1.0, 1.0, 2.0, 2.0), rect_rows(2.0, 2.0)).cell("FillForegnd", "#FFFF00").cell("LinePattern", "0");
    let over = picture(1.0, 1.0, 2.0, 2.0, foreign("Bitmap", "image/gif", gif_of(4, 4, &[part])));
    let pic = draw(&one_page(vec![yellow, over]));
    assert!(quarters(&pic, [RED, [255, 255, 0], GREEN, WHITE]), "the second block is the clear one: {:?}", pic.r.skipped);
}

#[test]
fn an_interlaced_gif_comes_out_with_its_rows_in_order() {
    // The order in which an interlaced file of 8 rows stores them: every eighth from 0, then from 4, then every fourth from 2, then every second from 1.
    let stored = [0u16, 4, 2, 6, 1, 3, 5, 7];
    let indices = stored.iter().flat_map(|&row| vec![u8::from(row >= 4); 8]).collect();
    let part = Part { interlaced: true, indices, ..Part::whole(8, 8, |_, _| 0) };
    let pic = gif_drawn(gif_of(8, 8, &[part]));
    assert!(quarters(&pic, [RED, RED, BLUE, BLUE]), "{:?}", pic.r.skipped);
}

#[test]
fn an_animated_gif_shows_its_first_frame() {
    let bytes = gif_of(4, 4, &[Part::whole(4, 4, |_, _| 0), Part::whole(4, 4, |_, _| 1)]);
    let pic = gif_drawn(bytes);
    assert!(quarters(&pic, [RED; 4]), "{:?}", pic.r.skipped);
}

#[test]
fn a_frame_smaller_than_the_screen_is_laid_at_its_place_on_a_clear_canvas() {
    let part = Part { left: 1, top: 1, ..Part::whole(2, 2, |_, _| 0) };
    let pic = gif_drawn(gif_of(4, 4, &[part]));
    assert!(pic.is_red(2.0, 2.0), "the block in the middle: {:?}", pic.r.skipped);
    assert!(pic.is_white(1.2, 2.8) && pic.is_white(2.8, 1.2) && pic.is_white(1.2, 1.2) && pic.is_white(2.8, 2.8), "the rest is clear");
}

#[test]
fn a_frame_that_reaches_past_the_screen_loses_what_is_outside() {
    let part = Part { left: 2, top: 2, ..Part::whole(4, 4, |_, _| 0) };
    let pic = gif_drawn(gif_of(4, 4, &[part]));
    assert!(pic.is_red(2.5, 1.5), "the bottom right quarter is covered: {:?}", pic.r.skipped);
    assert!(pic.is_white(1.5, 2.5) && pic.is_white(2.5, 2.5) && pic.is_white(1.5, 1.5), "and nothing else");
}

/// A TIFF of one or more RGB pages of 4 by 4 pixels, each a list of the four blocks' colours.
fn tiff_of(pages: &[[[u8; 3]; 4]], compression: Compression) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    {
        let mut encoder = TiffEncoder::new(&mut out).expect("a header").with_compression(compression);
        for colours in pages {
            let data: Vec<u8> = (0..4u16).flat_map(|y| (0..4u16).map(move |x| usize::from(blocks(x, y)))).flat_map(|i| colours[i]).collect();
            encoder.write_image::<colortype::RGB8>(4, 4, &data).expect("a page");
        }
    }
    out.into_inner()
}

#[test]
fn a_tiff_is_drawn_plain_and_with_lzw() {
    for (name, compression) in [("plain", Compression::Uncompressed), ("lzw", Compression::Lzw)] {
        let pic = tiff_drawn(tiff_of(&[PALETTE], compression));
        assert!(quarters(&pic, PALETTE), "{name}: {:?}", pic.r.skipped);
        assert!(pic.r.skipped.is_empty(), "{name}: {:?}", pic.r.skipped);
    }
}

#[test]
fn the_first_page_of_a_tiff_is_the_one_drawn() {
    let pic = tiff_drawn(tiff_of(&[[RED; 4], [BLUE; 4]], Compression::Uncompressed));
    assert!(quarters(&pic, [RED; 4]), "{:?}", pic.r.skipped);
}

#[test]
fn a_tiff_of_cmyk_colours_is_a_placeholder_that_names_its_form() {
    let mut out = Cursor::new(Vec::new());
    TiffEncoder::new(&mut out).expect("a header").write_image::<colortype::CMYK8>(4, 4, &[128u8; 64]).expect("a page");
    let pic = tiff_drawn(out.into_inner());
    let skip = pic.r.skipped.iter().find(|s| s.kind == SkipKind::PictureUndecoded).expect("a placeholder");
    assert!(skip.first.contains("a TIFF of CMYK colours"), "{}", skip.first);
}

/// An EMF+ file of one image object holding `image` (`side` by `side` pixels), drawn into its frame of 80 by 40 pixels.
fn emf_plus_with_image(image: &[u8], side: u16) -> Vec<u8> {
    let mut object = u32s(&[0xDBC0_1002, 1]);
    object.extend(i32s(&[i32::from(side), i32::from(side), 0]));
    object.extend(u32s(&[0x0026_200A, 1]));
    object.extend(image);
    let mut draw_image = u32s(&[0xFFFF_FFFF, 2]);
    draw_image.extend(f32s(&[0.0, 0.0, f32::from(side), f32::from(side)]));
    draw_image.extend(u32s(&[3]));
    draw_image.extend(f32s(&[0.0, 0.0, 80.0, 0.0, 0.0, 40.0]));
    emf(&[hp_flags(0), c(&[p(0x4008, 0x0501, &object)]), c(&[p(0x401B, 1, &draw_image)]), end_plus()])
}

#[test]
fn a_gif_and_a_tiff_inside_a_metafile_are_drawn() {
    let gif = gif_of(4, 4, &[Part::whole(4, 4, |_, _| 0)]);
    let tiff = tiff_of(&[[BLUE; 4]], Compression::Uncompressed);
    for (name, bytes, colour) in [("GIF", gif, RED), ("TIFF", tiff, BLUE)] {
        let file = emf_plus_with_image(&bytes, 4);
        let pic = draw(&one_page(vec![picture(1.0, 1.0, 2.0, 1.0, foreign("EnhMetaFile", "image/x-emf", file))]));
        assert!(pic.is(2.0, 1.5, (colour[0], colour[1], colour[2]), 14), "{name}: {:?}", pic.r.skipped);
    }
}
