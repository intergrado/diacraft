//! One choice turns another (`Choices::settle`), and `Choices::check` refuses in words what a dialog would have turned.

use diacraft_picture::{
    BmpChoices, Choices, ColorFormat, Field, GifChoices, JpegChoices, PictureError, PngChoices, RasterFormat, Reduction, TiffChoices, TiffCompression,
};

/// The colour formats of 1, 4 and 8 bits.
const FEW: [ColorFormat; 3] = [ColorFormat::Bilevel, ColorFormat::Color16, ColorFormat::Color256];

const FAX: [TiffCompression; 3] = [TiffCompression::Group3, TiffCompression::Group4, TiffCompression::ModifiedHuffman];

fn png(color: ColorFormat, reduction: Reduction) -> Choices {
    Choices::Png(PngChoices { color, reduction, ..PngChoices::default() })
}

fn bmp(run_lengths: bool, color: ColorFormat, reduction: Reduction) -> Choices {
    Choices::Bmp(BmpChoices { run_lengths, color, reduction })
}

fn tiff(compression: TiffCompression, color: ColorFormat) -> Choices {
    Choices::Tiff(TiffChoices { compression, color, reduction: Reduction::None })
}

/// The words of a refusal.
fn refused(choices: Choices) -> String {
    match choices.check() {
        Err(PictureError::Refused(why)) => why,
        other => panic!("not refused: {choices:?} gave {other:?}"),
    }
}

#[test]
fn the_bits_of_each_colour_format() {
    use ColorFormat::{Bilevel, Color16, Color256, Gray16, Gray256, High16, True24};
    let bits: Vec<u8> = [Bilevel, Color16, Color256, High16, True24, Gray16, Gray256].map(ColorFormat::bits).into();
    assert_eq!(bits, [1, 4, 8, 16, 24, 4, 8]);
}

#[test]
fn a_colour_format_of_1_4_or_8_bits_just_chosen_with_no_reduction_turns_the_reduction_to_adaptive() {
    for color in FEW {
        assert_eq!(png(color, Reduction::None).settle(Field::ColorFormat), png(color, Reduction::Adaptive), "PNG {color:?}");
        assert_eq!(bmp(false, color, Reduction::None).settle(Field::ColorFormat), bmp(false, color, Reduction::Adaptive), "BMP {color:?}");
    }
}

#[test]
fn a_colour_reduction_a_person_chose_stays() {
    for reduction in [Reduction::Diffusion, Reduction::Halftone] {
        assert_eq!(png(ColorFormat::Color256, reduction).settle(Field::ColorFormat), png(ColorFormat::Color256, reduction));
    }
    // None chosen after the format, and any format of more bits, keep it.
    assert_eq!(png(ColorFormat::Color256, Reduction::None).settle(Field::Reduction), png(ColorFormat::Color256, Reduction::None));
    assert_eq!(png(ColorFormat::True24, Reduction::None).settle(Field::ColorFormat), png(ColorFormat::True24, Reduction::None));
    assert_eq!(png(ColorFormat::Color256, Reduction::None).settle(Field::Interlace), png(ColorFormat::Color256, Reduction::None));
}

#[test]
fn a_fax_compression_turns_the_colour_format_to_bi_level() {
    for compression in FAX {
        for color in TiffChoices::color_formats() {
            let settled = tiff(compression, *color).settle(Field::Compression);
            assert_eq!(settled, tiff(compression, ColorFormat::Bilevel), "{compression:?} over {color:?}");
        }
    }
    for compression in [TiffCompression::None, TiffCompression::Packbits, TiffCompression::Lzw] {
        let settled = tiff(compression, ColorFormat::True24).settle(Field::Compression);
        assert_eq!(settled, tiff(compression, ColorFormat::True24));
    }
}

#[test]
fn a_colour_format_a_fax_compression_cannot_take_puts_the_compression_back_to_none() {
    for compression in FAX {
        for color in [ColorFormat::True24, ColorFormat::Gray16, ColorFormat::Gray256] {
            let settled = tiff(compression, color).settle(Field::ColorFormat);
            assert_eq!(settled, tiff(TiffCompression::None, color), "{color:?} over {compression:?}");
        }
        let bi_level = tiff(compression, ColorFormat::Bilevel);
        assert_eq!(bi_level.settle(Field::ColorFormat), bi_level);
    }
    let lzw = tiff(TiffCompression::Lzw, ColorFormat::True24);
    assert_eq!(lzw.settle(Field::ColorFormat), lzw);
}

#[test]
fn run_lengths_turn_any_other_colour_format_to_256_colour() {
    for color in [ColorFormat::Bilevel, ColorFormat::High16, ColorFormat::True24] {
        let settled = bmp(true, color, Reduction::None).settle(Field::Compression);
        assert_eq!(settled, bmp(true, ColorFormat::Color256, Reduction::Adaptive), "{color:?}");
    }
    for color in [ColorFormat::Color16, ColorFormat::Color256] {
        let settled = bmp(true, color, Reduction::Halftone).settle(Field::Compression);
        assert_eq!(settled, bmp(true, color, Reduction::Halftone), "{color:?}");
    }
    let off = bmp(false, ColorFormat::True24, Reduction::None);
    assert_eq!(off.settle(Field::Compression), off);
}

#[test]
fn a_colour_format_run_lengths_cannot_take_puts_the_compression_back_to_none() {
    for color in [ColorFormat::Bilevel, ColorFormat::High16, ColorFormat::True24] {
        let reduction = if color == ColorFormat::Bilevel { Reduction::Adaptive } else { Reduction::None };
        assert_eq!(bmp(true, color, Reduction::None).settle(Field::ColorFormat), bmp(false, color, reduction), "{color:?}");
    }
    for color in [ColorFormat::Color16, ColorFormat::Color256] {
        assert_eq!(bmp(true, color, Reduction::Halftone).settle(Field::ColorFormat), bmp(true, color, Reduction::Halftone));
    }
}

#[test]
fn check_accepts_the_first_states_and_no_reduction_with_few_colours() {
    for format in [RasterFormat::Png, RasterFormat::Jpeg, RasterFormat::Gif, RasterFormat::Tiff, RasterFormat::Bmp] {
        assert_eq!(Choices::first(format).check(), Ok(()), "{format:?}");
    }
    for color in FEW {
        assert_eq!(png(color, Reduction::None).check(), Ok(()), "{color:?}");
    }
}

#[test]
fn check_refuses_a_fax_compression_with_more_than_bi_level() {
    for compression in FAX {
        for color in [ColorFormat::True24, ColorFormat::Gray16, ColorFormat::Gray256] {
            let why = refused(tiff(compression, color));
            assert_eq!(why, "Group 3, Group 4 and Modified Huffman compression take Bi-level color only");
        }
        assert_eq!(tiff(compression, ColorFormat::Bilevel).check(), Ok(()));
    }
}

#[test]
fn check_refuses_run_lengths_with_another_colour_format_than_16_or_256_colour() {
    for color in [ColorFormat::Bilevel, ColorFormat::High16, ColorFormat::True24] {
        let why = refused(bmp(true, color, Reduction::None));
        assert_eq!(why, "run-length compression takes 16 color or 256 color only");
    }
}

#[test]
fn check_refuses_what_a_type_does_not_offer() {
    assert_eq!(refused(png(ColorFormat::High16, Reduction::None)), "PNG does not offer this color format");
    assert_eq!(refused(png(ColorFormat::Gray256, Reduction::None)), "PNG does not offer this color format");
    assert_eq!(refused(tiff(TiffCompression::None, ColorFormat::Color256)), "TIFF does not offer this color format");
    assert_eq!(refused(bmp(false, ColorFormat::Gray16, Reduction::None)), "BMP does not offer this color format");
    assert_eq!(refused(bmp(false, ColorFormat::True24, Reduction::Diffusion)), "BMP does not offer this color reduction");
    let adaptive = Choices::Tiff(TiffChoices { reduction: Reduction::Adaptive, ..TiffChoices::default() });
    assert_eq!(refused(adaptive), "TIFF does not offer this color reduction");
    let gif = Choices::Gif(GifChoices::default());
    assert_eq!(gif.check(), Ok(()));
    let jpeg = |quality| Choices::Jpeg(JpegChoices { quality, ..JpegChoices::default() });
    assert_eq!(jpeg(0).check(), Ok(()));
    assert_eq!(jpeg(100).check(), Ok(()));
    assert_eq!(refused(jpeg(101)), "JPG quality is 0 to 100");
    assert_eq!(refused(jpeg(255)), "JPG quality is 0 to 100");
}

/// Every state a dialog can reach from a first state: one change, then `settle`.
fn after_one_change(choices: Choices) -> Vec<(Choices, Field)> {
    let mut out = Vec::new();
    match choices {
        Choices::Png(c) => {
            out.extend(PngChoices::color_formats().iter().map(|&color| (Choices::Png(PngChoices { color, ..c }), Field::ColorFormat)));
            out.extend(PngChoices::reductions().iter().map(|&reduction| (Choices::Png(PngChoices { reduction, ..c }), Field::Reduction)));
        }
        Choices::Bmp(c) => {
            out.extend(BmpChoices::color_formats().iter().map(|&color| (Choices::Bmp(BmpChoices { color, ..c }), Field::ColorFormat)));
            out.extend(BmpChoices::reductions().iter().map(|&reduction| (Choices::Bmp(BmpChoices { reduction, ..c }), Field::Reduction)));
            out.extend([false, true].map(|run_lengths| (Choices::Bmp(BmpChoices { run_lengths, ..c }), Field::Compression)));
        }
        Choices::Tiff(c) => {
            out.extend(TiffChoices::color_formats().iter().map(|&color| (Choices::Tiff(TiffChoices { color, ..c }), Field::ColorFormat)));
            out.extend(TiffChoices::reductions().iter().map(|&reduction| (Choices::Tiff(TiffChoices { reduction, ..c }), Field::Reduction)));
            let compressions = TiffChoices::compressions().iter();
            out.extend(compressions.map(|&compression| (Choices::Tiff(TiffChoices { compression, ..c }), Field::Compression)));
        }
        _ => {}
    }
    out
}

#[test]
fn no_change_in_a_dialog_leaves_a_state_check_refuses() {
    for format in [RasterFormat::Png, RasterFormat::Tiff, RasterFormat::Bmp] {
        let mut states = vec![Choices::first(format)];
        let mut at = 0;
        while let Some(&state) = states.get(at) {
            at += 1;
            for (changed, field) in after_one_change(state) {
                let settled = changed.settle(field);
                assert_eq!(settled.check(), Ok(()), "{state:?} then {field:?} gave {settled:?}");
                if !states.contains(&settled) {
                    states.push(settled);
                }
            }
        }
        assert!(states.len() > 10, "{format:?}: {} states", states.len());
    }
}

#[test]
fn a_see_through_colour_a_bi_level_png_cannot_show_is_refused_in_words() {
    let why = PictureError::Refused("a Bi-level PNG takes black or white as its see-through color only".to_owned());
    let bi_level = png(ColorFormat::Bilevel, Reduction::Adaptive);
    for color in [[255, 0, 0], [0, 0, 1], [254, 254, 254]] {
        assert_eq!(bi_level.check_see_through(Some(color)), Err(why.clone()), "{color:?}");
    }
    for color in [None, Some([0, 0, 0]), Some([255, 255, 255])] {
        assert_eq!(bi_level.check_see_through(color), Ok(()), "{color:?}");
    }
    let others = [png(ColorFormat::Color256, Reduction::Adaptive), png(ColorFormat::True24, Reduction::None), Choices::first(RasterFormat::Gif)];
    for choices in others {
        assert_eq!(choices.check_see_through(Some([255, 0, 0])), Ok(()), "{choices:?}");
    }
}
