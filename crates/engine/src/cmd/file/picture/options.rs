//! The choices of a raster picture, as `options` names them: the output options of PNG, GIF, TIFF, BMP and JPG.

use diacraft_picture::{
    Choices, ColorFormat, Common, Field, JpegColor, JpegOperation, RasterFormat, Reduction, Resolution, Rotation, Size, SizeUnit, TiffCompression,
};
use serde_json::{Map, Value};

use crate::Result;
use crate::error::{bad, shown};

/// The keys every raster type takes.
const COMMON_KEYS: [&str; 6] = ["background", "rotation", "flip_horizontal", "flip_vertical", "resolution", "size"];

/// The choices of one raster picture.
pub(super) struct RasterAsk {
    pub(super) choices: Choices,
    pub(super) common: Common,
    pub(super) resolution: Resolution,
    pub(super) size: Size,
}

impl RasterAsk {
    /// The first state of the dialog of `format`: the screen's resolution and the source's size, on white.
    pub(super) fn first(format: RasterFormat) -> RasterAsk {
        RasterAsk { choices: Choices::first(format), common: Common::default(), resolution: Resolution::Screen, size: Size::Source }
    }

    /// What `options`, an object, asks of a picture of `format`: a key the type does not have, a word that is not in a list, and a pair
    /// of choices that do not go together are refused.
    pub(super) fn of(options: &Value, format: RasterFormat, cmd: &str) -> Result<RasterAsk> {
        let Value::Object(map) = options else {
            return Err(bad(cmd, "`options` must be an object of choices"));
        };
        for key in map.keys() {
            if !(COMMON_KEYS.contains(&key.as_str()) || keys_of(format).contains(&key.as_str())) {
                return Err(bad(cmd, format!("`options.{}` is not a choice of a {} picture", shown(key), name_of(format))));
            }
        }
        let mut ask = RasterAsk::first(format);
        ask.common = common_of(map, cmd)?;
        if let Some(resolution) = map.get("resolution") {
            ask.resolution = resolution_of(resolution, cmd)?;
        }
        if let Some(size) = map.get("size") {
            ask.size = size_of(size, cmd)?;
        }
        ask.choices = choices_of(map, ask.choices, cmd)?;
        ask.choices.check().map_err(|why| bad(cmd, why.to_string()))?;
        Ok(ask)
    }
}

/// The keys a type takes beside [`COMMON_KEYS`].
fn keys_of(format: RasterFormat) -> &'static [&'static str] {
    match format {
        RasterFormat::Png => &["interlace", "color_format", "color_reduction", "transparent_color"],
        RasterFormat::Gif => &["interlace", "color_reduction", "transparent_color"],
        RasterFormat::Tiff | RasterFormat::Bmp => &["compression", "color_format", "color_reduction"],
        RasterFormat::Jpeg => &["operation", "color_format", "quality"],
    }
}

fn name_of(format: RasterFormat) -> &'static str {
    match format {
        RasterFormat::Png => "PNG",
        RasterFormat::Gif => "GIF",
        RasterFormat::Tiff => "TIFF",
        RasterFormat::Bmp => "BMP",
        RasterFormat::Jpeg => "JPG",
    }
}

/// The type's own choices with those of `map` put in: one choice may turn another, as a dialog shows it, when only one of them is given.
fn choices_of(map: &Map<String, Value>, first: Choices, cmd: &str) -> Result<Choices> {
    let (compressed, colored) = (map.contains_key("compression"), map.contains_key("color_format"));
    let reduced = map.contains_key("color_reduction");
    let choices = match first {
        Choices::Png(mut png) => {
            png.interlace = boolean(map, "interlace", cmd)?.unwrap_or(png.interlace);
            png.color = color_of(map, cmd)?.unwrap_or(png.color);
            png.reduction = reduction_of(map, cmd)?.unwrap_or(png.reduction);
            Choices::Png(png)
        }
        Choices::Gif(mut gif) => {
            gif.interlace = boolean(map, "interlace", cmd)?.unwrap_or(gif.interlace);
            gif.reduction = reduction_of(map, cmd)?.unwrap_or(gif.reduction);
            Choices::Gif(gif)
        }
        Choices::Tiff(mut tiff) => {
            tiff.compression = tiff_compression_of(map, cmd)?.unwrap_or(tiff.compression);
            tiff.color = color_of(map, cmd)?.unwrap_or(tiff.color);
            tiff.reduction = reduction_of(map, cmd)?.unwrap_or(tiff.reduction);
            Choices::Tiff(tiff)
        }
        Choices::Bmp(mut bmp) => {
            bmp.run_lengths = run_lengths_of(map, cmd)?.unwrap_or(bmp.run_lengths);
            bmp.color = color_of(map, cmd)?.unwrap_or(bmp.color);
            bmp.reduction = reduction_of(map, cmd)?.unwrap_or(bmp.reduction);
            Choices::Bmp(bmp)
        }
        Choices::Jpeg(mut jpeg) => {
            jpeg.operation = operation_of(map, cmd)?.unwrap_or(jpeg.operation);
            jpeg.color = jpeg_color_of(map, cmd)?.unwrap_or(jpeg.color);
            jpeg.quality = quality_of(map, cmd)?.unwrap_or(jpeg.quality);
            Choices::Jpeg(jpeg)
        }
    };
    Ok(match (compressed, colored) {
        (true, false) => choices.settle(Field::Compression),
        (false, true) if !reduced => choices.settle(Field::ColorFormat),
        _ => choices,
    })
}

fn common_of(map: &Map<String, Value>, cmd: &str) -> Result<Common> {
    let first = Common::default();
    let rotation = match word(map, "rotation", cmd)? {
        None => first.rotation,
        Some("none") => Rotation::None,
        Some("left") => Rotation::Left,
        Some("right") => Rotation::Right,
        Some(_) => return Err(bad(cmd, "`options.rotation` must be `none`, `left` or `right`")),
    };
    Ok(Common {
        background: colour(map, "background", cmd)?.unwrap_or(first.background),
        transparent_color: colour(map, "transparent_color", cmd)?,
        rotation,
        flip_horizontal: boolean(map, "flip_horizontal", cmd)?.unwrap_or(false),
        flip_vertical: boolean(map, "flip_vertical", cmd)?.unwrap_or(false),
    })
}

fn boolean(map: &Map<String, Value>, key: &str, cmd: &str) -> Result<Option<bool>> {
    match map.get(key) {
        None => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(bad(cmd, format!("`options.{key}` must be true or false"))),
    }
}

fn word<'a>(map: &'a Map<String, Value>, key: &str, cmd: &str) -> Result<Option<&'a str>> {
    match map.get(key) {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => Err(bad(cmd, format!("`options.{key}` must be a word"))),
    }
}

/// A colour as `#RRGGBB`.
fn colour(map: &Map<String, Value>, key: &str, cmd: &str) -> Result<Option<[u8; 3]>> {
    let Some(text) = word(map, key, cmd)? else {
        return Ok(None);
    };
    let digits = text.strip_prefix('#').filter(|d| d.len() == 6 && d.bytes().all(|b| b.is_ascii_hexdigit()));
    let pair = |d: &str, at: usize| d.get(at..at + 2).and_then(|p| u8::from_str_radix(p, 16).ok()).unwrap_or_default();
    digits.map(|d| Some([pair(d, 0), pair(d, 2), pair(d, 4)])).ok_or_else(|| bad(cmd, format!("`options.{key}` must be a color as #RRGGBB")))
}

fn color_of(map: &Map<String, Value>, cmd: &str) -> Result<Option<ColorFormat>> {
    let Some(word) = word(map, "color_format", cmd)? else {
        return Ok(None);
    };
    Ok(Some(match word {
        "bilevel" => ColorFormat::Bilevel,
        "color16" => ColorFormat::Color16,
        "color256" => ColorFormat::Color256,
        "high16" => ColorFormat::High16,
        "true24" => ColorFormat::True24,
        "gray16" => ColorFormat::Gray16,
        "gray256" => ColorFormat::Gray256,
        _ => return Err(bad(cmd, "`options.color_format` must be `bilevel`, `color16`, `color256`, `high16`, `true24`, `gray16` or `gray256`")),
    }))
}

fn reduction_of(map: &Map<String, Value>, cmd: &str) -> Result<Option<Reduction>> {
    let Some(word) = word(map, "color_reduction", cmd)? else {
        return Ok(None);
    };
    Ok(Some(match word {
        "none" => Reduction::None,
        "adaptive" => Reduction::Adaptive,
        "diffusion" => Reduction::Diffusion,
        "halftone" => Reduction::Halftone,
        _ => return Err(bad(cmd, "`options.color_reduction` must be `none`, `adaptive`, `diffusion` or `halftone`")),
    }))
}

fn tiff_compression_of(map: &Map<String, Value>, cmd: &str) -> Result<Option<TiffCompression>> {
    let Some(word) = word(map, "compression", cmd)? else {
        return Ok(None);
    };
    Ok(Some(match word {
        "none" => TiffCompression::None,
        "group3" => TiffCompression::Group3,
        "packbits" => TiffCompression::Packbits,
        "group4" => TiffCompression::Group4,
        "lzw" => TiffCompression::Lzw,
        "modified_huffman" => TiffCompression::ModifiedHuffman,
        _ => {
            let why = "`options.compression` of a TIFF must be `none`, `group3`, `packbits`, `group4`, `lzw` or `modified_huffman`";
            return Err(bad(cmd, why));
        }
    }))
}

fn run_lengths_of(map: &Map<String, Value>, cmd: &str) -> Result<Option<bool>> {
    match word(map, "compression", cmd)? {
        None => Ok(None),
        Some("none") => Ok(Some(false)),
        Some("rle") => Ok(Some(true)),
        Some(_) => Err(bad(cmd, "`options.compression` of a BMP must be `none` or `rle`")),
    }
}

fn operation_of(map: &Map<String, Value>, cmd: &str) -> Result<Option<JpegOperation>> {
    match word(map, "operation", cmd)? {
        None => Ok(None),
        Some("baseline") => Ok(Some(JpegOperation::Baseline)),
        Some("progressive") => Ok(Some(JpegOperation::Progressive)),
        Some(_) => Err(bad(cmd, "`options.operation` must be `baseline` or `progressive`")),
    }
}

fn jpeg_color_of(map: &Map<String, Value>, cmd: &str) -> Result<Option<JpegColor>> {
    match word(map, "color_format", cmd)? {
        None => Ok(None),
        Some("rgb") => Ok(Some(JpegColor::Rgb)),
        Some("ycc") => Ok(Some(JpegColor::Ycc)),
        Some("gray") => Ok(Some(JpegColor::Gray)),
        Some("cmyk") => Ok(Some(JpegColor::Cmyk)),
        Some(_) => Err(bad(cmd, "`options.color_format` of a JPG must be `rgb`, `ycc`, `gray` or `cmyk`")),
    }
}

fn quality_of(map: &Map<String, Value>, cmd: &str) -> Result<Option<u8>> {
    let Some(value) = map.get("quality") else {
        return Ok(None);
    };
    let quality = value.as_u64().and_then(|q| u8::try_from(q).ok()).filter(|q| *q <= 100);
    quality.map(Some).ok_or_else(|| bad(cmd, "`options.quality` is a whole number from 0 to 100"))
}

/// An object of numbers with no key beside `keys`.
fn object<'a>(value: &'a Value, keys: &[&str], name: &str, cmd: &str) -> Result<&'a Map<String, Value>> {
    let why = || bad(cmd, format!("`options.{name}` must be `screen`, `printer`, `source` or an object of {}", keys.join(", ")));
    let Value::Object(map) = value else {
        return Err(why());
    };
    if map.keys().any(|k| !keys.contains(&k.as_str())) {
        return Err(why());
    }
    Ok(map)
}

fn number(map: &Map<String, Value>, key: &str, name: &str, cmd: &str) -> Result<f64> {
    map.get(key).and_then(Value::as_f64).ok_or_else(|| bad(cmd, format!("`options.{name}` needs a number `{key}`")))
}

fn resolution_of(value: &Value, cmd: &str) -> Result<Resolution> {
    match value.as_str() {
        Some("screen") => Ok(Resolution::Screen),
        Some("printer") => Ok(Resolution::Printer),
        Some("source") => Ok(Resolution::Source),
        _ => {
            let map = object(value, &["x", "y"], "resolution", cmd)?;
            Ok(Resolution::Custom { x: number(map, "x", "resolution", cmd)?, y: number(map, "y", "resolution", cmd)? })
        }
    }
}

fn size_of(value: &Value, cmd: &str) -> Result<Size> {
    match value.as_str() {
        Some("screen") => Ok(Size::Screen),
        Some("printer") => Ok(Size::Printer),
        Some("source") => Ok(Size::Source),
        _ => {
            let map = object(value, &["width", "height", "unit"], "size", cmd)?;
            let unit = match map.get("unit").and_then(Value::as_str) {
                Some("px") => SizeUnit::Pixels,
                Some("cm") => SizeUnit::Centimeters,
                Some("in") => SizeUnit::Inches,
                _ => return Err(bad(cmd, "`options.size` needs a `unit` of `px`, `cm` or `in`")),
            };
            Ok(Size::Custom { width: number(map, "width", "size", cmd)?, height: number(map, "height", "size", cmd)?, unit })
        }
    }
}
