//! The choices of the output options dialogs: their first states and the lists they offer.

use diacraft_picture::{
    BmpChoices, Choices, ColorFormat, Common, GifChoices, JpegChoices, JpegColor, JpegOperation, PngChoices, RasterFormat, Reduction, Rotation,
    TiffChoices, TiffCompression,
};

#[test]
fn every_type_shares_a_white_background_no_see_through_colour_and_no_turn() {
    let common =
        Common { background: [255, 255, 255], transparent_color: None, rotation: Rotation::None, flip_horizontal: false, flip_vertical: false };
    assert_eq!(Common::default(), common);
    assert_eq!(Common::rotations(), [Rotation::None, Rotation::Left, Rotation::Right]);
}

#[test]
fn each_file_type_opens_with_the_first_state_of_its_dialog() {
    let png = PngChoices { interlace: true, color: ColorFormat::True24, reduction: Reduction::None };
    let gif = GifChoices { interlace: true, reduction: Reduction::Adaptive };
    let tiff = TiffChoices { compression: TiffCompression::None, color: ColorFormat::True24, reduction: Reduction::None };
    let bmp = BmpChoices { run_lengths: false, color: ColorFormat::True24, reduction: Reduction::None };
    let jpeg = JpegChoices { operation: JpegOperation::Baseline, color: JpegColor::Rgb, quality: 75 };
    assert_eq!(Choices::first(RasterFormat::Png), Choices::Png(png));
    assert_eq!(Choices::first(RasterFormat::Gif), Choices::Gif(gif));
    assert_eq!(Choices::first(RasterFormat::Tiff), Choices::Tiff(tiff));
    assert_eq!(Choices::first(RasterFormat::Bmp), Choices::Bmp(bmp));
    assert_eq!(Choices::first(RasterFormat::Jpeg), Choices::Jpeg(jpeg));
    for format in [RasterFormat::Png, RasterFormat::Jpeg, RasterFormat::Gif, RasterFormat::Tiff, RasterFormat::Bmp] {
        assert_eq!(Choices::first(format).format(), format);
    }
}

#[test]
fn each_file_type_offers_the_lists_of_its_dialog() {
    use ColorFormat::{Bilevel, Color16, Color256, Gray16, Gray256, High16, True24};
    use Reduction::{Adaptive, Diffusion, Halftone, None};
    assert_eq!(PngChoices::color_formats(), [Bilevel, Color16, Color256, True24]);
    assert_eq!(PngChoices::reductions(), [None, Adaptive, Diffusion, Halftone]);
    assert_eq!(GifChoices::reductions(), [None, Adaptive, Diffusion, Halftone]);
    assert_eq!(TiffChoices::color_formats(), [Bilevel, True24, Gray16, Gray256]);
    assert_eq!(TiffChoices::reductions(), [None, Diffusion, Halftone]);
    assert_eq!(
        TiffChoices::compressions(),
        [
            TiffCompression::None,
            TiffCompression::Group3,
            TiffCompression::Packbits,
            TiffCompression::Group4,
            TiffCompression::Lzw,
            TiffCompression::ModifiedHuffman
        ]
    );
    assert_eq!(BmpChoices::color_formats(), [Bilevel, Color16, Color256, High16, True24]);
    assert_eq!(BmpChoices::reductions(), [None, Adaptive, Halftone]);
    assert_eq!(JpegChoices::operations(), [JpegOperation::Baseline, JpegOperation::Progressive]);
    assert_eq!(JpegChoices::color_formats(), [JpegColor::Rgb, JpegColor::Ycc, JpegColor::Gray, JpegColor::Cmyk]);
}
