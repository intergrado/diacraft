//! The GIF writer: what a GIF reader gets back from the bytes of `write::gif`, interlaced and plain.

use diacraft_picture::{ColorFormat, GifChoices, Pixels, Reduction, reduce, write};

/// What a reader finds in the one frame of a GIF, its rows put back in order.
struct Decoded {
    size: (u16, u16),
    interlaced: bool,
    see_through: Option<u8>,
    /// The colour of each pixel, row by row from the top; `None` where it is see-through.
    colors: Vec<Option<[u8; 3]>>,
}

#[test]
fn a_gif_reads_back_its_own_colours_at_any_height_interlaced_and_plain() {
    for height in [1, 2, 5, 8, 9, 17] {
        // Every row differs from every other, so a row in the wrong pass shows.
        let pixels = picture(3, height, |x, y| [low(y * 13), low(x * 70), 201, 255]);
        for interlace in [false, true] {
            let read = decoded(&written(&pixels, interlace, Reduction::Adaptive));
            assert_eq!(read.size, (3, u16::try_from(height).unwrap()));
            assert_eq!(read.interlaced, interlace, "height {height}");
            assert_eq!(read.see_through, None, "height {height}");
            assert_eq!(read.colors, own_colors(&pixels), "height {height}, interlace {interlace}");
        }
    }
}

#[test]
fn every_reduction_keeps_the_colours_of_a_picture_that_has_no_more_than_256() {
    let pixels = picture(5, 9, |x, y| [low((x + y) % 5 * 53), low(y % 3 * 101), 33, 255]);
    for &reduction in GifChoices::reductions() {
        let read = decoded(&written(&pixels, true, reduction));
        assert_eq!(read.colors, own_colors(&pixels), "{reduction:?}");
    }
}

#[test]
fn exactly_256_colours_are_all_kept() {
    let pixels = picture(16, 16, |x, y| [low(y * 16 + x), low(y * 7), low(x * 3), 255]);
    for interlace in [false, true] {
        let read = decoded(&written(&pixels, interlace, Reduction::Adaptive));
        assert_eq!(read.see_through, None);
        assert_eq!(read.colors, own_colors(&pixels), "interlace {interlace}");
    }
}

#[test]
fn a_picture_of_one_colour_and_a_picture_of_one_pixel_read_back() {
    let flat = picture(4, 3, |_, _| [10, 200, 30, 255]);
    let black = picture(1, 1, |_, _| [0, 0, 0, 255]);
    let white = picture(1, 1, |_, _| [255; 4]);
    for pixels in [flat, black, white] {
        for interlace in [false, true] {
            let read = decoded(&written(&pixels, interlace, Reduction::Adaptive));
            assert_eq!(read.see_through, None);
            assert_eq!(read.colors, own_colors(&pixels), "{pixels:?}");
        }
    }
}

#[test]
fn a_pixel_under_half_opacity_takes_the_see_through_index() {
    let alphas = [0, 127, 128, 255];
    let pixels = picture(4, 5, |x, y| [low(x * 60), low(y * 50), 90, alphas[usize::try_from(x).unwrap()]]);
    for interlace in [false, true] {
        let read = decoded(&written(&pixels, interlace, Reduction::Adaptive));
        assert_eq!(read.see_through, Some(0), "entry 0 is kept for it");
        assert_eq!(read.colors, own_colors(&pixels), "interlace {interlace}");
    }
    let nothing = picture(2, 2, |_, _| [1, 2, 3, 0]);
    let read = decoded(&written(&nothing, true, Reduction::Adaptive));
    assert_eq!(read.see_through, Some(0));
    assert_eq!(read.colors, [None; 4]);
}

#[test]
fn the_see_through_entry_leaves_room_for_255_colours() {
    let pixels = picture(16, 16, |x, y| {
        let n = y * 16 + x;
        [low(n), low(n * 3), 7, if n == 0 { 0 } else { 255 }]
    });
    let read = decoded(&written(&pixels, true, Reduction::Adaptive));
    assert_eq!(read.see_through, Some(0));
    assert_eq!(read.colors, own_colors(&pixels));
}

#[test]
fn a_picture_of_more_colours_is_written_as_the_chosen_reduction_makes_it() {
    let pixels = picture(32, 20, |x, y| [low(x * 8), low(y * 12), low(x * y), if x + y == 0 { 0 } else { 255 }]);
    for &reduction in GifChoices::reductions() {
        let reduced = reduce(&pixels, ColorFormat::Color256, reduction);
        let entry = |index: u8| (Some(index) != reduced.transparent).then(|| reduced.palette[usize::from(index)]);
        let expected: Vec<Option<[u8; 3]>> = reduced.indices.iter().map(|&index| entry(index)).collect();
        for interlace in [false, true] {
            let read = decoded(&written(&pixels, interlace, reduction));
            assert_eq!(read.see_through, reduced.transparent, "{reduction:?}");
            assert_eq!(read.colors, expected, "{reduction:?}, interlace {interlace}");
        }
    }
}

#[test]
fn a_gif_holds_one_frame_with_its_control_block_and_no_comment() {
    let pixels = picture(6, 6, |x, y| [low(x * 40), low(y * 40), 0, 255]);
    for interlace in [false, true] {
        // The label of the graphic control extension, then the introducer of a picture.
        assert_eq!(blocks(&written(&pixels, interlace, Reduction::Adaptive)), [0xf9, 0x2c]);
    }
}

fn written(pixels: &Pixels, interlace: bool, reduction: Reduction) -> Vec<u8> {
    write::gif(pixels, &GifChoices { interlace, reduction }).unwrap()
}

/// Reads a GIF with the crate's decoder.
fn decoded(bytes: &[u8]) -> Decoded {
    let mut decoder = ::gif::DecodeOptions::new().read_info(bytes).unwrap();
    let size = (decoder.width(), decoder.height());
    let frame = decoder.next_frame_info().unwrap().expect("a frame");
    assert_eq!((frame.left, frame.top, frame.width, frame.height), (0, 0, size.0, size.1), "the frame is the whole picture");
    let (interlaced, see_through) = (frame.interlaced, frame.transparent);
    let mut indices = vec![0; decoder.buffer_size()];
    decoder.read_into_buffer(&mut indices).unwrap();
    let palette = decoder.palette().unwrap();
    let color = |index: u8| <[u8; 3]>::try_from(&palette[usize::from(index) * 3..][..3]).unwrap();
    let colors = indices.iter().map(|&index| (Some(index) != see_through).then(|| color(index))).collect();
    assert!(decoder.next_frame_info().unwrap().is_none(), "one frame");
    Decoded { size, interlaced, see_through, colors }
}

/// What a reader must get back of a picture whose colours all fit: nothing where a pixel is under half opacity.
fn own_colors(pixels: &Pixels) -> Vec<Option<[u8; 3]>> {
    pixels.rgba().as_chunks::<4>().0.iter().map(|&[r, g, b, a]| (a >= 128).then_some([r, g, b])).collect()
}

/// The label of each extension and 0x2C for each picture, in the order the file holds them.
fn blocks(bytes: &[u8]) -> Vec<u8> {
    assert_eq!(&bytes[..6], b"GIF89a");
    let mut at = 13 + table_len(bytes[10]);
    let mut found = Vec::new();
    loop {
        match bytes[at] {
            0x21 => {
                found.push(bytes[at + 1]);
                at = after_sub_blocks(bytes, at + 2);
            }
            0x2c => {
                found.push(0x2c);
                // The descriptor's 10 bytes, its colour table, then the code size before the data.
                at = after_sub_blocks(bytes, at + 11 + table_len(bytes[at + 9]));
            }
            0x3b => {
                assert_eq!(at + 1, bytes.len(), "nothing after the trailer");
                return found;
            }
            other => panic!("a block that starts with {other:#04x}"),
        }
    }
}

/// The bytes of the colour table that `flags` announces.
fn table_len(flags: u8) -> usize {
    if flags & 0x80 == 0 { 0 } else { 3 * (2 << (flags & 7)) }
}

fn after_sub_blocks(bytes: &[u8], mut at: usize) -> usize {
    while bytes[at] != 0 {
        at += 1 + usize::from(bytes[at]);
    }
    at + 1
}

/// A picture of `width` by `height` pixels, each as `at` gives it.
fn picture(width: u32, height: u32, at: impl Fn(u32, u32) -> [u8; 4]) -> Pixels {
    let mut rgba = Vec::new();
    for y in 0..height {
        for x in 0..width {
            rgba.extend(at(x, y));
        }
    }
    Pixels::new(width, height, rgba, (96.0, 96.0)).unwrap()
}

/// The lowest byte of `n`.
fn low(n: u32) -> u8 {
    n.to_le_bytes()[0]
}
