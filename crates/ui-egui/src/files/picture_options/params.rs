//! What the output options card sends `file.export`: the part, the numbers typed held to their ranges, and the choices under the names the engine has for them.

use diacraft_i18n::tl;
use diacraft_picture::{
    Choices, ColorFormat, JpegColor, JpegOperation, RasterFormat, Reduction, Resolution, Rotation, Size, SizePlan, SizeUnit, TiffCompression,
};
use serde_json::{Map, Value, json};

use super::chosen::{Chosen, Pick};
use super::{Boxes, Densities, Errors};
use crate::files::save_kinds::extension_of;

/// The custom resolutions a person may type, in pixels to the inch.
const CUSTOM_PPI: std::ops::RangeInclusive<f64> = 32.0..=400.0;

/// What kind of picture a file name asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PictureType {
    /// Made of pixels: its options are asked.
    Raster(RasterFormat),
    Svg,
    /// An EMF or a WMF, compressed or not.
    Metafile,
}

/// The picture `path` names, by its ending in any case; `None` for a file that is no picture of shapes (a diagram inside a picture among them).
pub(crate) fn picture_type(path: &str) -> Option<PictureType> {
    Some(match extension_of(path)?.to_ascii_lowercase().as_str() {
        "png" => PictureType::Raster(RasterFormat::Png),
        "jpg" | "jpeg" | "jpe" | "jfif" => PictureType::Raster(RasterFormat::Jpeg),
        "gif" => PictureType::Raster(RasterFormat::Gif),
        "tif" | "tiff" => PictureType::Raster(RasterFormat::Tiff),
        "bmp" | "dib" => PictureType::Raster(RasterFormat::Bmp),
        "svg" | "svgz" => PictureType::Svg,
        "emf" | "wmf" | "emz" | "wmz" => PictureType::Metafile,
        _ => return None,
    })
}

/// Adds the part a picture is of: the shapes that were selected, and else the box round every shape, or for an SVG the page.
pub(crate) fn add_scope(params: &mut Value, of: PictureType, selection: Option<&(u32, Vec<u32>)>) {
    match selection {
        Some((page, shapes)) => {
            params["page"] = json!(page);
            params["scope"] = json!("selection");
            params["shapes"] = json!(shapes);
        }
        None => params["scope"] = json!(if of == PictureType::Svg { "page" } else { "content" }),
    }
}

/// Adds the choices of the card, and the densities of the screen and the printer, to `params`.
pub(super) fn add_options(params: &mut Value, chosen: &Chosen, at: Densities) {
    params["options"] = options(chosen);
    params["screen_ppi"] = json!(at.screen);
    params["printer_ppi"] = json!(at.printer);
}

/// Reads the numbers typed into `chosen`, or says what is wrong with them under their boxes. `inches` is the size of the part, once known.
pub(super) fn take_numbers(chosen: &mut Chosen, boxes: &Boxes, inches: Option<(f64, f64)>, at: Densities) -> Result<(), Errors> {
    let mut errors = Errors::default();
    if let Choices::Jpeg(mut jpeg) = chosen.choices {
        match boxes.quality.trim().parse::<u8>().ok().filter(|quality| *quality <= 100) {
            Some(quality) => {
                jpeg.quality = quality;
                chosen.choices = Choices::Jpeg(jpeg);
            }
            None => errors.quality = Some(tl!("Type a quality from 0 to 100.")),
        }
    }
    if chosen.resolution == Pick::Custom {
        match pair(&boxes.resolution, |ppi| CUSTOM_PPI.contains(&ppi)) {
            Some(typed) => chosen.custom_resolution = Some(typed),
            None => errors.resolution = Some(tl!("Type a resolution from 32 to 400 pixels per inch.")),
        }
    }
    if chosen.size == Pick::Custom {
        match pair(&boxes.size, |side| side > 0.0) {
            Some(typed) => chosen.custom_size = Some(typed),
            None => errors.size = Some(tl!("Type a width and a height greater than 0.")),
        }
    }
    if errors.resolution.is_none() && errors.size.is_none() {
        errors.size = too_large(chosen, inches, at);
    }
    if errors == Errors::default() { Ok(()) } else { Err(errors) }
}

/// The resolution a greyed pair of boxes shows for `pick`: the screen's, or the printer's.
pub(super) fn given_resolution(pick: Pick, at: Densities) -> (f64, f64) {
    let ppi = if pick == Pick::Printer { at.printer } else { at.screen };
    (ppi, ppi)
}

/// The inches a greyed pair of boxes shows for `pick`, of a part `inches` wide and high. The printer's size is the part's screen pixels at the
/// printer's resolution.
pub(super) fn given_inches(pick: Pick, inches: (f64, f64), at: Densities) -> (f64, f64) {
    if pick != Pick::Printer {
        return inches;
    }
    let on_paper = |side: f64| (side * at.screen).round().max(1.0) / at.printer;
    (on_paper(inches.0), on_paper(inches.1))
}

pub(super) fn color_word(color: ColorFormat) -> &'static str {
    match color {
        ColorFormat::Bilevel => "bilevel",
        ColorFormat::Color16 => "color16",
        ColorFormat::Color256 => "color256",
        ColorFormat::High16 => "high16",
        ColorFormat::True24 => "true24",
        ColorFormat::Gray16 => "gray16",
        ColorFormat::Gray256 => "gray256",
    }
}

pub(super) fn reduction_word(reduction: Reduction) -> &'static str {
    match reduction {
        Reduction::None => "none",
        Reduction::Adaptive => "adaptive",
        Reduction::Diffusion => "diffusion",
        Reduction::Halftone => "halftone",
    }
}

pub(super) fn compression_word(compression: TiffCompression) -> &'static str {
    match compression {
        TiffCompression::None => "none",
        TiffCompression::Group3 => "group3",
        TiffCompression::Packbits => "packbits",
        TiffCompression::Group4 => "group4",
        TiffCompression::Lzw => "lzw",
        TiffCompression::ModifiedHuffman => "modified_huffman",
    }
}

pub(super) fn operation_word(operation: JpegOperation) -> &'static str {
    match operation {
        JpegOperation::Baseline => "baseline",
        JpegOperation::Progressive => "progressive",
    }
}

pub(super) fn jpeg_color_word(color: JpegColor) -> &'static str {
    match color {
        JpegColor::Rgb => "rgb",
        JpegColor::Ycc => "ycc",
        JpegColor::Gray => "gray",
        JpegColor::Cmyk => "cmyk",
    }
}

pub(super) fn rotation_word(rotation: Rotation) -> &'static str {
    match rotation {
        Rotation::None => "none",
        Rotation::Left => "left",
        Rotation::Right => "right",
    }
}

pub(super) fn pick_word(pick: Pick) -> &'static str {
    match pick {
        Pick::Screen => "screen",
        Pick::Printer => "printer",
        Pick::Source => "source",
        Pick::Custom => "custom",
    }
}

pub(super) fn unit_word(unit: SizeUnit) -> &'static str {
    match unit {
        SizeUnit::Pixels => "px",
        SizeUnit::Centimeters => "cm",
        SizeUnit::Inches => "in",
    }
}

/// A color as `#rrggbb`.
pub(super) fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Two numbers typed, both finite and `good`.
fn pair(text: &[String; 2], good: impl Fn(f64) -> bool) -> Option<(f64, f64)> {
    let number = |text: &str| text.trim().replace(',', ".").parse::<f64>().ok().filter(|n| n.is_finite() && good(*n));
    Some((number(&text[0])?, number(&text[1])?))
}

/// What is said under the size boxes when the picture would be past what a picture holds.
fn too_large(chosen: &Chosen, inches: Option<(f64, f64)>, at: Densities) -> Option<&'static str> {
    let plan = SizePlan::of(inches?, resolution_of(chosen), size_of(chosen), at.screen, at.printer);
    plan.is_err().then(|| tl!("That size is too large for a picture."))
}

fn resolution_of(chosen: &Chosen) -> Resolution {
    match chosen.resolution {
        Pick::Screen => Resolution::Screen,
        Pick::Printer => Resolution::Printer,
        Pick::Source => Resolution::Source,
        Pick::Custom => {
            let (x, y) = chosen.custom_resolution.unwrap_or((96.0, 96.0));
            Resolution::Custom { x, y }
        }
    }
}

fn size_of(chosen: &Chosen) -> Size {
    match chosen.size {
        Pick::Screen => Size::Screen,
        Pick::Printer => Size::Printer,
        Pick::Source => Size::Source,
        Pick::Custom => {
            let (width, height) = chosen.custom_size.unwrap_or((1.0, 1.0));
            Size::Custom { width, height, unit: chosen.unit }
        }
    }
}

/// The `options` of `file.export` for the choices of the card.
fn options(chosen: &Chosen) -> Value {
    let mut map = Map::new();
    let common = chosen.common;
    map.insert("background".to_owned(), json!(hex(common.background)));
    map.insert("rotation".to_owned(), json!(rotation_word(common.rotation)));
    map.insert("flip_horizontal".to_owned(), json!(common.flip_horizontal));
    map.insert("flip_vertical".to_owned(), json!(common.flip_vertical));
    let resolution = match resolution_of(chosen) {
        Resolution::Custom { x, y } => json!({"x": x, "y": y}),
        _ => json!(pick_word(chosen.resolution)),
    };
    let size = match size_of(chosen) {
        Size::Custom { width, height, unit } => json!({"width": width, "height": height, "unit": unit_word(unit)}),
        _ => json!(pick_word(chosen.size)),
    };
    map.insert("resolution".to_owned(), resolution);
    map.insert("size".to_owned(), size);
    type_options(chosen.choices, &mut map);
    if let Some(color) = chosen.see_through_written() {
        map.insert("transparent_color".to_owned(), json!(hex(color)));
    }
    Value::Object(map)
}

/// The keys the type alone takes.
fn type_options(choices: Choices, map: &mut Map<String, Value>) {
    let mut put = |key: &str, value: Value| {
        map.insert(key.to_owned(), value);
    };
    match choices {
        Choices::Png(png) => {
            put("interlace", json!(png.interlace));
            put("color_format", json!(color_word(png.color)));
            put("color_reduction", json!(reduction_word(png.reduction)));
        }
        Choices::Gif(gif) => {
            put("interlace", json!(gif.interlace));
            put("color_reduction", json!(reduction_word(gif.reduction)));
        }
        Choices::Tiff(tiff) => {
            put("compression", json!(compression_word(tiff.compression)));
            put("color_format", json!(color_word(tiff.color)));
            put("color_reduction", json!(reduction_word(tiff.reduction)));
        }
        Choices::Bmp(bmp) => {
            put("compression", json!(if bmp.run_lengths { "rle" } else { "none" }));
            put("color_format", json!(color_word(bmp.color)));
            put("color_reduction", json!(reduction_word(bmp.reduction)));
        }
        Choices::Jpeg(jpeg) => {
            put("operation", json!(operation_word(jpeg.operation)));
            put("color_format", json!(jpeg_color_word(jpeg.color)));
            put("quality", json!(jpeg.quality));
        }
    }
}
