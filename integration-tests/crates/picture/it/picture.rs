//! `write::picture`: the choices are checked, the picture is staged, and the file type's writer is called.

use diacraft_picture::write::picture;
use diacraft_picture::{BmpChoices, Choices, ColorFormat, Common, PictureError, Pixels, PngChoices, RasterFormat, TiffChoices};

/// A white square and a red one.
fn squares() -> Pixels {
    Pixels::new(2, 1, vec![255, 255, 255, 255, 255, 0, 0, 255], (96.0, 96.0)).unwrap()
}

fn refused(choices: Choices) -> String {
    match picture(squares(), &Common::default(), &choices) {
        Err(PictureError::Refused(why)) => why,
        other => panic!("not refused: {other:?}"),
    }
}

fn bytes(common: &Common, choices: &Choices) -> Vec<u8> {
    picture(squares(), common, choices).unwrap()
}

#[test]
fn a_choice_that_is_not_allowed_is_refused_before_anything_is_written() {
    let png = Choices::Png(PngChoices { color: ColorFormat::High16, ..PngChoices::default() });
    assert_eq!(refused(png), "PNG does not offer this color format");
    let bmp = Choices::Bmp(BmpChoices { run_lengths: true, ..BmpChoices::default() });
    assert_eq!(refused(bmp), "run-length compression takes 16 color or 256 color only");
}

#[test]
fn the_see_through_colour_applies_to_png_and_gif() {
    let see_through = Common { transparent_color: Some([255, 255, 255]), ..Common::default() };
    for format in [RasterFormat::Png, RasterFormat::Gif] {
        let choices = Choices::first(format);
        assert_ne!(bytes(&see_through, &choices), bytes(&Common::default(), &choices), "{format:?}");
    }
}

#[test]
fn bmp_and_tiff_have_no_see_through_colour_and_show_the_background() {
    let yellow = Common { background: [255, 255, 0], ..Common::default() };
    let see_through = Common { transparent_color: Some([255, 255, 255]), ..Common::default() };
    let holed = Pixels::new(2, 1, vec![0, 0, 0, 0, 255, 0, 0, 255], (96.0, 96.0)).unwrap();
    let filled = Pixels::new(2, 1, vec![255, 255, 0, 255, 255, 0, 0, 255], (96.0, 96.0)).unwrap();
    // In 256 colours a see-through pixel takes an entry of its own, so the file would tell.
    let few = Choices::Bmp(BmpChoices { color: ColorFormat::Color256, ..BmpChoices::default() });
    for choices in [few, Choices::Bmp(BmpChoices::default()), Choices::Tiff(TiffChoices::default())] {
        assert_eq!(bytes(&see_through, &choices), bytes(&Common::default(), &choices), "{choices:?}");
        let under = picture(holed.clone(), &yellow, &choices).unwrap();
        assert_eq!(under, picture(filled.clone(), &yellow, &choices).unwrap(), "{choices:?}");
    }
}

#[test]
fn the_stage_runs_before_the_writer() {
    let flipped = Common { flip_horizontal: true, ..Common::default() };
    let choices = Choices::first(RasterFormat::Bmp);
    let swapped = Pixels::new(2, 1, vec![255, 0, 0, 255, 255, 255, 255, 255], (96.0, 96.0)).unwrap();
    assert_eq!(bytes(&flipped, &choices), picture(swapped, &Common::default(), &choices).unwrap());
}

#[test]
fn a_bi_level_png_leaves_out_a_see_through_colour_it_cannot_show() {
    let choices = Choices::Png(PngChoices { color: ColorFormat::Bilevel, ..PngChoices::default() });
    let see_through = |color| Common { transparent_color: Some(color), ..Common::default() };
    // The squares are white and red: with red, the file is the one written with no see-through colour.
    assert_eq!(bytes(&see_through([255, 0, 0]), &choices), bytes(&Common::default(), &choices));
    assert_ne!(bytes(&see_through([255, 255, 255]), &choices), bytes(&Common::default(), &choices));
}
