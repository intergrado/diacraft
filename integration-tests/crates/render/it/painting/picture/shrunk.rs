//! A bitmap shown smaller than its pixels keeps its thin lines and stays sharp: it is made smaller, by steps of the square root of two, before it is
//! painted. The tests read the ink that each dark line leaves in the frame against what an area average would leave, at places a line meets the pixels of
//! the frame every way, and how far small letters stand from that average.

use diacraft_doc::Document;
use diacraft_render::{Limits, Parallel, Renderer, View};
use diacraft_testkit::build::ShapeBuilder;

use crate::painting::picture::pictures::{foreign, picture, png_of};
use crate::support::meta_build::{dib_24, emf, stretch_dibits};
use crate::support::*;

const WHITE: [u8; 4] = [255, 255, 255, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];
/// The distance of the lines of a test picture, in its pixels.
const APART: u32 = 83;
/// Ratios of the pixels of a picture to those of the frame, from the square root of two to 8, at which a line keeps at least four fifths of its ink.
const RATIOS: [f64; 10] = [1.42, 1.5, 1.7, 1.9, 2.2, 2.8, 3.3, 3.9, 5.5, 7.7];
/// How many phases the box of a picture is moved by, in eighths of a pixel of the frame.
const PHASES: u32 = 8;

/// The pixels a line of one pixel is at: every `APART`, from half of it, with room to the end.
fn lines(of: u32) -> impl Iterator<Item = u32> {
    (APART / 2..of.saturating_sub(APART / 2)).step_by(APART as usize)
}

/// A white picture of `w` by `h` with black lines of one pixel down it (`upright`), or across it.
fn ruled(w: u32, h: u32, upright: bool) -> Vec<u8> {
    let along = if upright { w } else { h };
    let at: Vec<u32> = lines(along).collect();
    png_of(w, h, |x, y| if at.contains(&(if upright { x } else { y })) { BLACK } else { WHITE })
}

fn png_doc(shape: ShapeBuilder) -> Document {
    one_page(vec![shape])
}

/// How dark the pixel at `(x, y)` of the frame is: the alpha it has over its red, so a pixel that is not drawn has none.
fn dark(pic: &Pic, x: i64, y: i64) -> f64 {
    let i = (y * i64::from(pic.r.width) + x) as usize * 4;
    f64::from(pic.r.rgba_premul[i + 3].saturating_sub(pic.r.rgba_premul[i]))
}

/// The darkness of the pixels within three of `center` along `x` in the row `y`, or along `y` in the column `x`.
fn ink_at(pic: &Pic, center: f64, other: i64, upright: bool) -> f64 {
    let c = center.floor() as i64;
    (c - 3..=c + 3).map(|p| if upright { dark(pic, p, other) } else { dark(pic, other, p) }).sum()
}

/// Every line of a picture shown `ratio` to 1 across (`upright`) or down, at every phase, as the least share of its ink that it keeps.
fn least_ink(ratio: f64, upright: bool) -> f64 {
    let long = (ratio * 300.0).round() as u32;
    let data = if upright { ruled(long, 16, true) } else { ruled(16, long, false) };
    let want = 255.0 * 300.0 / f64::from(long);
    let mut least = f64::MAX;
    for phase in 0..PHASES {
        let shift = f64::from(phase) / f64::from(PHASES) / PPI;
        let data = foreign("Bitmap", "image/png", data.clone());
        let shape = if upright { picture(0.5 + shift, 1.0, 3.0, 0.16, data) } else { picture(1.0, 0.5 + shift, 0.16, 3.0, data) };
        let pic = draw(&png_doc(shape));
        for line in lines(long) {
            let ink = if upright {
                ink_at(&pic, (0.5 + shift) * PPI + (f64::from(line) + 0.5) * 300.0 / f64::from(long), 292, true)
            } else {
                // The first row of the picture is at the top of its box.
                let top = 4.0 - (0.5 + shift + 3.0);
                ink_at(&pic, top * PPI + (f64::from(line) + 0.5) * 300.0 / f64::from(long), 108, false)
            };
            least = least.min(ink / want);
        }
    }
    least
}

#[test]
fn a_line_down_a_shrunk_picture_keeps_its_ink_at_every_phase() {
    for ratio in RATIOS {
        let least = least_ink(ratio, true);
        assert!(least >= 0.8, "at {ratio} to 1 a line keeps {least:.2} of its ink");
    }
}

#[test]
fn a_line_across_a_picture_squeezed_one_way_keeps_its_ink() {
    // The box of 0.16 by 3 inches shows the 16 pixels across at their size and the pixels down smaller: only the way down is made smaller.
    for ratio in RATIOS {
        let least = least_ink(ratio, false);
        assert!(least >= 0.8, "at {ratio} to 1 a line keeps {least:.2} of its ink");
    }
}

#[test]
fn a_picture_turned_a_quarter_keeps_its_lines() {
    // The ratio is of the picture's own ways: its lines run down it and lie across the frame once it is turned.
    let long = 1_170;
    let shape = picture(2.0, 0.5, 3.0, 0.16, foreign("Bitmap", "image/png", ruled(long, 16, true))).cell("Angle", "1.5707963267948966");
    let pic = draw(&png_doc(shape));
    let want = 255.0 * 300.0 / f64::from(long);
    for line in lines(long) {
        let row = 350.0 - (f64::from(line) + 0.5) * 300.0 / f64::from(long);
        let ink = ink_at(&pic, row, 192, false);
        assert!(ink >= 0.8 * want, "the line at {line}: {ink:.0} of {want:.0}");
    }
}

#[test]
fn a_picture_of_an_odd_size_does_not_shift_and_keeps_its_last_column() {
    // 645 pixels in 3 inches. The first third black ends where it did, and the line at the last column is there.
    let data = png_of(645, 16, |x, _| if x < 215 || x == 644 { BLACK } else { WHITE });
    let pic = draw(&png_doc(picture(0.5, 1.0, 3.0, 0.16, foreign("Bitmap", "image/png", data))));
    let block = (50..300).map(|x| dark(&pic, x, 292)).sum::<f64>() / 255.0;
    assert!((block - 100.0).abs() < 0.6, "the black third ends at its place: {block:.2} pixels of it");
    let want = 255.0 * 300.0 / 645.0;
    let last = ink_at(&pic, 50.0 + 644.5 * 300.0 / 645.0, 292, true);
    assert!(last >= 0.9 * want, "the last column: {last:.0} of {want:.0}");
}

#[test]
fn a_bitmap_of_a_metafile_shown_small_keeps_its_lines() {
    // A bitmap of 600 by 600 pixels in a box of 600/390 inches, 3.9 to 1.
    let (side, apart) = (600, 50);
    let pixels: Vec<[u8; 3]> = (0..side).flat_map(|_| (0..side).map(move |x| if x % apart == apart / 2 { [0; 3] } else { [255; 3] })).collect();
    let records = [stretch_dibits([0, 0, 80, 40], &dib_24(side, side, &pixels), 0x00CC_0020)];
    let wide = f64::from(side) / 390.0;
    let doc = png_doc(picture(0.5, 0.5, wide, wide, foreign("EnhMetaFile", "image/x-emf", emf(&records))));
    let pic = draw(&doc);
    let shown = wide * PPI / f64::from(side);
    let row = ((4.0 - 0.5 - wide / 2.0) * PPI) as i64;
    for line in (apart / 2..side).step_by(apart as usize) {
        let ink = ink_at(&pic, 0.5 * PPI + (f64::from(line) + 0.5) * shown, row, true);
        assert!(ink >= 0.8 * 255.0 * shown, "the line at {line}: {ink:.0}");
    }
}

/// Small letters as a picture at 150 to the inch holds them: upright strokes of one pixel and short bars.
fn letters(x: u32, y: u32) -> [u8; 4] {
    let (at, row) = (x % 8, y % 14);
    let ink = row < 9 && (at == 1 || (at == 4 && row % 4 == 0) || ((at == 2 || at == 3) && row % 8 == 0));
    if ink { BLACK } else { WHITE }
}

#[test]
fn small_letters_of_a_picture_at_150_to_the_inch_stay_sharp_at_96() {
    let doc = png_doc(picture(0.5, 0.5, 3.0, 2.0, foreign("Bitmap", "image/png", png_of(450, 300, letters))));
    let mut renderer = Renderer::new();
    renderer.set_limits(Limits::unlimited_time());
    let frame = renderer.render(&doc, 1, &View::fit_page(&doc, 1, 96.0).expect("the page has a size"));
    // The box is 288 by 192 pixels of the frame from (48, 144), and a pixel of it covers 25 by 25 sixteenths of the picture's pixels.
    let cover = |pixel: u32, source: u32| (16 * source + 16).min(25 * pixel + 25).saturating_sub((16 * source).max(25 * pixel));
    let under = |pixel: u32| 25 * pixel / 16..=(25 * pixel + 24) / 16;
    let mut squares = 0.0;
    for j in 1..191 {
        for i in 1..287 {
            let sum: u32 = under(j).flat_map(|y| under(i).map(move |x| cover(i, x) * cover(j, y) * u32::from(letters(x, y)[0]))).sum();
            let at = ((144 + j) * frame.width + 48 + i) as usize * 4;
            squares += (f64::from(frame.rgba_premul[at]) - f64::from(sum) / 625.0).powi(2);
        }
    }
    // The root of the mean square of the differences from the exact area average, in levels of 255: some 23 by these steps, some 35 by halvings alone.
    let off = (squares / f64::from(190_u32 * 286)).sqrt();
    assert!(off < 29.0, "{off:.1} levels from the area average");
}

#[test]
fn every_lane_line_of_a_shrunk_picture_of_a_drawing_is_there() {
    // A drawing of 644 by 438 pixels with lanes, 3 inches wide at 96 pixels to the inch. Its dark lines are one pixel wide, of gray 89.
    let bytes = include_bytes!("own.png").to_vec();
    let (width, height) = (644.0, 438.0);
    let (wide, high) = (3.0, 3.0 * height / width);
    let doc = png_doc(picture(0.5, 0.5, wide, high, foreign("Bitmap", "image/png", bytes)));
    let mut renderer = Renderer::new();
    renderer.set_limits(Limits::unlimited_time());
    let view = View::fit_page(&doc, 1, 96.0).expect("the page has a size");
    let pic = Pic { r: renderer.render(&doc, 1, &view), ppi: 96.0, page_h: 4.0 };
    let scale = wide * 96.0 / width;
    let (left, top) = (0.5 * 96.0, (4.0 - 0.5 - high) * 96.0);
    let want = (255.0 - 89.0) * scale;
    // The lines across, at a column clear of the boxes, and the lines down, at a row clear of them.
    let across = [0.0, 151.0, 300.0, 437.0].map(|row| ink_at(&pic, top + (row + 0.5) * scale, (left + 600.5 * scale) as i64, false));
    let down = [0.0, 30.0, 643.0].map(|column| ink_at(&pic, left + (column + 0.5) * scale, (top + 425.5 * scale) as i64, true));
    for (what, ink) in [("across", &across[..]), ("down", &down[..])] {
        for (at, ink) in ink.iter().enumerate() {
            assert!(*ink >= 0.6 * want, "the line {what} {at}: {ink:.0} of {want:.0}, all {ink:?}");
        }
    }
}

/// A picture of `side` pixels of lines each 100 from the next, shown an inch wide (10 to 1 for 1000 pixels).
fn many_pixels(side: u32) -> Document {
    let data = png_of(side, side, |x, _| if x % 100 == 50 { BLACK } else { WHITE });
    png_doc(picture(0.5, 0.5, 1.0, 1.0, foreign("Bitmap", "image/png", data)))
}

fn lines_drawn(pic: &Pic) -> Vec<f64> {
    (0..10).map(|j| ink_at(pic, 50.0 + f64::from(j * 100 + 50) * 0.1 + 0.05, 300, true)).collect()
}

#[test]
fn a_frame_with_no_work_to_halve_draws_the_picture_from_all_its_pixels_and_says_nothing_new() {
    let doc = many_pixels(1_000);
    let mut whole = Renderer::new();
    whole.set_limits(Limits::unlimited_time());
    let halved = draw_with(&mut whole, &doc);
    assert!(lines_drawn(&halved).iter().all(|&ink| ink > 15.0), "{:?}", lines_drawn(&halved));
    // Enough to decode and paint it (some 16,300 units), not to halve it besides (some 20,500).
    let mut short = Renderer::new();
    short.set_limits(Limits { max_work: 18_000, ..Limits::unlimited_time() });
    let plain = draw_with(&mut short, &doc);
    assert_eq!(plain.r.skipped, [], "nothing is left out");
    assert!(lines_drawn(&plain).iter().any(|&ink| ink < 1.0), "drawn from all its pixels, which the sampler skips: {:?}", lines_drawn(&plain));
}

#[test]
fn a_shrunk_picture_is_the_same_at_every_thread_count() {
    let data = png_of(1_200, 800, |x, y| if x % 37 == 0 || y % 29 == 0 { BLACK } else { WHITE });
    let mut shapes = vec![picture(0.5, 0.5, 3.0, 2.0, foreign("Bitmap", "image/png", data))];
    shapes.extend((2..80).map(|id| {
        let at = f64::from(id % 10) * 0.3;
        rect(id, at, 3.0 - at * 0.3, 0.2, 0.2)
    }));
    let doc = one_page(shapes);
    let frame = |threads: usize| {
        let mut renderer = Renderer::new();
        renderer.set_limits(Limits::unlimited_time());
        renderer.set_parallel(Parallel::eager(threads));
        draw_with(&mut renderer, &doc).r.rgba_premul
    };
    let one = frame(1);
    assert_eq!(one, frame(4));
}
