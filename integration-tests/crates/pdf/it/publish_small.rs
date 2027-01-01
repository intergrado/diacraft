//! A published file in black alone, one of minimum size, and the options of a file together.

use diacraft_doc::{Document, RowKey};
use diacraft_pdf::{PublishOptions, Published};
use diacraft_picture::{JpegChoices, JpegColor, Pixels, write};
use diacraft_testkit::build::ShapeBuilder;

use crate::catalog::Catalog;
use crate::pdf::foreign;
use crate::publish::{open, options, publishes, three_pages, whole};
use crate::readback::{PaintedPicture, Seen, read_page};
use crate::support::{base, close, geometry_of, one_page, page, rect, rect_rows, shape_at};

const BLACK: [u8; 3] = [0, 0, 0];
const WHITE: [u8; 3] = [255, 255, 255];

fn smallest() -> PublishOptions {
    PublishOptions { smallest: true, ..options() }
}

/// The pixels of a photograph of `side` by `side`: no two alike beside each other, a white corner, and `alpha` for all of them.
fn pixels(side: u32, alpha: u8) -> Vec<u8> {
    let mut state = 7u32;
    let mut made = Vec::new();
    for at in 0..side * side {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let [_, a, b, c] = state.to_le_bytes();
        let corner = at / side < side / 4 && at % side < side / 4;
        made.extend(if corner { [255, 255, 255, alpha] } else { [a, b, c, alpha] });
    }
    made
}

fn png_of(side: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, side, side);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().expect("a header").write_image_data(rgba).expect("pixels");
    out
}

/// A photograph as a camera writes it: a JPEG, with a remark on where it was taken.
fn photograph(side: u32) -> Vec<u8> {
    let pixels = Pixels::new(side, side, pixels(side, 255), (96.0, 96.0)).expect("pixels");
    let file = write::jpeg(&pixels, &JpegChoices { color: JpegColor::Ycc, quality: 60, ..JpegChoices::default() }).expect("a JPEG");
    let remark = segment(b"Exif\0\0 taken at 48.8584 N");
    [&file[..2], &remark[..], &file[2..]].concat()
}

/// A segment of a camera's remarks.
fn segment(remark: &[u8]) -> Vec<u8> {
    let length = u16::try_from(remark.len() + 2).expect("a short remark").to_be_bytes();
    [&[0xff, 0xe1][..], &length[..], remark].concat()
}

/// A picture shape with its lower left corner at (x, y), `inches` each way.
fn picture_at(id: u32, (x, y): (f64, f64), inches: f64, kind: &str, file: Vec<u8>) -> ShapeBuilder {
    geometry_of(shape_at(id, x, y, inches, inches), rect_rows(inches, inches))
        .cell("FillPattern", "0")
        .cell("LinePattern", "0")
        .foreign(foreign(kind, file))
}

fn publishes_page(doc: &Document, options: &PublishOptions) -> Published {
    publishes(doc, &whole(doc, &[1]), options)
}

/// The only picture of page 1.
fn picture_of(out: &Published) -> PaintedPicture {
    let mut seen = read_page(&out.bytes, 0);
    assert_eq!(seen.pictures.len(), 1);
    seen.pictures.remove(0)
}

/// How often the file holds a picture as a JPEG.
fn jpegs(out: &Published) -> usize {
    String::from_utf8_lossy(&out.bytes).matches("/DCTDecode").count()
}

/// The numbers of every operator that sets a colour in the content of page 1, which is read word by word: a line does not end after each operator.
fn colour_numbers(bytes: &[u8]) -> Vec<f64> {
    let pdf = open(bytes);
    let content = String::from_utf8_lossy(pdf.pages()[0].page_stream().expect("a content stream")).into_owned();
    let (mut operands, mut found) = (Vec::new(), Vec::new());
    for word in content.split(|c: char| c.is_ascii_whitespace() || "/[]()<>".contains(c)).filter(|word| !word.is_empty()) {
        if let Ok(number) = word.parse::<f64>() {
            operands.push(number);
            continue;
        }
        if ["g", "G", "rg", "RG", "sc", "SC", "scn", "SCN"].contains(&word) {
            found.append(&mut operands);
        }
        operands.clear();
    }
    found
}

/// A yellow band, a white box with a blue line, a half see-through green box, a blue word and a photograph.
fn colourful() -> Document {
    let band = rect(1, 0.0, 3.0, 4.0, 1.0).cell("FillForegnd", "#FFFF00").cell("LinePattern", "0");
    let white = rect(2, 0.25, 1.75, 1.0, 1.0).cell("FillForegnd", "#FFFFFF").cell("LineColor", "#0000FF");
    let clear = rect(3, 1.5, 1.75, 1.0, 1.0).cell("FillForegnd", "#00FF00").cell("FillForegndTrans", "0.5").cell("LinePattern", "0");
    let word = rect(4, 2.75, 1.75, 1.0, 1.0).cell("FillPattern", "0").cell("LinePattern", "0").text("Blue").row_cell(
        "Character",
        None,
        RowKey::Ix(0),
        "Color",
        "#0000FF",
    );
    let photo = picture_at(5, (0.25, 0.25), 1.0, "image/png", png_of(40, &pixels(40, 255)));
    one_page(vec![band, white, clear, word, photo])
}

/// Whether everything painted is black or white.
fn is_black_and_white(seen: &Seen) {
    let paths = seen.paths.iter().map(|path| path.rgba.expect("a colour and no pattern"));
    for [r, g, b, _] in paths.chain(seen.glyphs.iter().map(|glyph| glyph.rgba)) {
        assert!([BLACK, WHITE].contains(&[r, g, b]), "{:?}", [r, g, b]);
    }
    for picture in seen.every_picture() {
        assert!(picture.samples.iter().all(|sample| [0, 255].contains(sample)));
    }
}

#[test]
fn all_black_leaves_only_black_and_white_and_white_stays_white() {
    let doc = colourful();
    let out = publishes_page(&doc, &PublishOptions { all_black: true, ..options() });
    let seen = read_page(&out.bytes, 0);
    is_black_and_white(&seen);
    assert_eq!(seen.with_colour(BLACK).len(), 3, "the band, the blue line and the green box");
    assert_eq!(seen.with_colour(WHITE).len(), 1, "the white box");
    let clear = seen.with_colour(BLACK).into_iter().filter_map(|path| path.rgba).filter(|rgba| rgba[3] < 255).count();
    assert_eq!(clear, 1, "the green box is as see-through as it was");
    assert_eq!(seen.text(), "Blue");
    let picture = picture_of(&out);
    assert!(picture.samples.contains(&0) && picture.samples.contains(&255), "the photograph's white corner stays");
    let numbers = colour_numbers(&out.bytes);
    assert!(!numbers.is_empty() && numbers.iter().all(|number| close(*number, 0.0) || close(*number, 1.0)), "{numbers:?}");
    let coloured = publishes_page(&doc, &options());
    assert_eq!(read_page(&coloured.bytes, 0).with_colour([255, 255, 0]).len(), 1, "without the option the band is yellow");
}

#[test]
fn a_picture_finer_than_150_to_the_inch_comes_back_at_150() {
    let doc = one_page(vec![picture_at(1, (1.0, 1.0), 1.0, "image/png", png_of(600, &pixels(600, 255)))]);
    let (standard, small) = (publishes_page(&doc, &options()), publishes_page(&doc, &smallest()));
    let (whole, less) = (picture_of(&standard), picture_of(&small));
    assert_eq!((whole.width, whole.height), (600, 600));
    assert_eq!((less.width, less.height), (150, 150));
    let same = [(whole.bbox.x0, less.bbox.x0), (whole.bbox.y0, less.bbox.y0), (whole.bbox.x1, less.bbox.x1), (whole.bbox.y1, less.bbox.y1)];
    assert!(same.iter().all(|(a, b)| close(*a, *b)), "{same:?}");
    assert!(small.bytes.len() < standard.bytes.len());
    assert_eq!(less.samples[..3], [255; 3], "its white corner");
    assert_eq!(jpegs(&small), 0, "it was no photograph");
}

#[test]
fn a_photograph_keeps_its_own_file_but_for_what_the_camera_says() {
    let file = photograph(200);
    let doc = one_page(vec![picture_at(1, (1.0, 1.0), 2.0, "image/jpeg", file.clone())]);
    let (standard, small) = (publishes_page(&doc, &options()), publishes_page(&doc, &smallest()));
    assert_eq!((jpegs(&standard), jpegs(&small)), (0, 1));
    assert!(small.bytes.len() < standard.bytes.len());
    let picture = picture_of(&small);
    assert_eq!((picture.width, picture.height), (200, 200));
    let holds = |bytes: &[u8]| small.bytes.windows(bytes.len()).any(|found| found == bytes);
    assert!(holds(&file[file.len() / 2..]), "the picture is not written again");
    assert!(!holds(b"Exif") && !holds(b"48.8584"), "where it was taken is not told");
}

#[test]
fn a_photograph_finer_than_150_to_the_inch_is_a_smaller_photograph() {
    let doc = one_page(vec![picture_at(1, (1.0, 1.0), 0.5, "image/jpeg", photograph(300))]);
    let small = publishes_page(&doc, &smallest());
    let picture = picture_of(&small);
    assert_eq!((picture.width, picture.height, jpegs(&small)), (75, 75, 1));
}

#[test]
fn a_see_through_picture_stays_see_through_when_it_is_made_smaller() {
    let doc = one_page(vec![picture_at(1, (1.0, 1.0), 0.5, "image/png", png_of(300, &pixels(300, 128)))]);
    let picture = picture_of(&publishes_page(&doc, &smallest()));
    assert_eq!((picture.width, picture.height), (75, 75));
    let alpha = picture.alpha.expect("a soft mask");
    assert_eq!(alpha.len(), 75 * 75);
    assert!(alpha.iter().all(|sample| *sample == 128));
}

#[test]
fn a_picture_is_as_fine_as_the_largest_place_it_is_drawn_at_needs() {
    let file = png_of(300, &pixels(300, 255));
    let large = |inches: f64| page(4.0, 4.0).shape(picture_at(1, (0.5, 0.5), inches, "image/png", file.clone()));
    let doc = base().page(1, large(0.5)).page(2, large(1.0)).build();
    let small = publishes(&doc, &whole(&doc, &[1, 2]), &smallest());
    for n in 0..2 {
        let found: Vec<(u32, u32)> = read_page(&small.bytes, n).pictures.iter().map(|picture| (picture.width, picture.height)).collect();
        assert_eq!(found, [(150, 150)], "page {n}");
    }
    let doc = base().page(1, large(0.5)).page(2, large(2.0)).build();
    let pages = whole(&doc, &[1, 2]);
    assert!(publishes(&doc, &pages, &smallest()).bytes == publishes(&doc, &pages, &options()).bytes, "page 2 needs every pixel");
}

#[test]
fn a_file_with_nothing_to_make_smaller_has_the_bytes_of_the_standard_one() {
    let doc = three_pages();
    let pages = whole(&doc, &[1, 2, 3]);
    for compress in [false, true] {
        let standard = publishes(&doc, &pages, &PublishOptions { compress, ..options() });
        let small = publishes(&doc, &pages, &PublishOptions { compress, ..smallest() });
        assert!(standard.bytes == small.bytes, "no picture");
    }
}

#[test]
fn a_file_of_minimum_size_is_never_the_larger() {
    let white = vec![255; 4 * 600 * 600];
    let flat = png_of(600, &white);
    for file in [flat, png_of(8, &pixels(8, 255)), png_of(160, &pixels(160, 200))] {
        let doc = one_page(vec![picture_at(1, (1.0, 1.0), 1.0, "image/png", file)]);
        assert!(publishes_page(&doc, &smallest()).bytes.len() <= publishes_page(&doc, &options()).bytes.len());
    }
}

#[test]
fn every_choice_of_the_four_options_gives_three_pages_that_open() {
    let doc = three_pages();
    let pages = whole(&doc, &[1, 2, 3]);
    for choice in 0..16u8 {
        let [tags, archive, all_black, smallest] = [1, 2, 4, 8].map(|bit| choice & bit != 0);
        let options = PublishOptions { tags, archive, all_black, smallest, language: Some("en-US".to_owned()), ..options() };
        let out = publishes(&doc, &pages, &options);
        assert_eq!((out.pages, open(&out.bytes).pages().len()), (3, 3), "{options:?}");
        assert_eq!(out.archive.map(|level| level.name()), archive.then_some(if tags { "PDF/A-2a" } else { "PDF/A-2b" }));
        let catalog = Catalog::open(&out.bytes);
        assert_eq!(catalog.is_tagged(), tags);
        for (n, text) in ["oneweb", "two", "three"].into_iter().enumerate() {
            let seen = read_page(&out.bytes, n);
            assert_eq!(seen.text(), text, "{options:?}");
            assert_eq!((seen.marks_left_open(), seen.marks_at_once), (0, usize::from(tags)));
        }
    }
}
