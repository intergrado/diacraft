//! What a picture is asked to be beside its page, its resolution and its text: the part of the drawing, the choices of its type and those of a published PDF, read from the line into the
//! parameters `file.export` takes.

use clap::ArgMatches;
use diacraft_engine::shown;
use serde_json::{Map, Value, json};

use super::{Format, PdfParams, flag, one};

/// The words of `--part`.
pub const PART_WORDS: [&str; 3] = ["page", "content", "selection"];

/// The words of `--colors`: those of a PNG, a TIFF and a BMP, then those of a JPG.
pub const COLOR_WORDS: [&str; 11] = ["bilevel", "16", "256", "high", "true", "gray16", "gray256", "rgb", "ycc", "gray", "cmyk"];

/// The words of `--reduction`.
pub const REDUCTION_WORDS: [&str; 4] = ["none", "adaptive", "diffusion", "halftone"];

/// The words of `--compression`: those of a TIFF, then the one only a BMP has.
pub const COMPRESSION_WORDS: [&str; 7] = ["none", "group3", "packbits", "group4", "lzw", "modified_huffman", "rle"];

/// The words of `--rotate`.
pub const ROTATE_WORDS: [&str; 2] = ["left", "right"];

/// The words of `--flip`.
pub const FLIP_WORDS: [&str; 3] = ["horizontal", "vertical", "both"];

/// The colors of a JPG, which `--colors` and `file.export` call alike.
const JPG_COLORS: [&str; 4] = ["rgb", "ycc", "gray", "cmyk"];

/// The most shape IDs `--shapes` lists: a longer list is a typing mistake.
const MOST_SHAPES: usize = 100_000;

/// The most characters of a value that a refusal repeats.
const MOST_SHOWN: usize = 64;

/// The raster types.
const RASTER: [Format; 5] = [Format::Png, Format::Jpg, Format::Gif, Format::Tiff, Format::Bmp];

/// The types that are a picture of a page or of shapes.
const PICTURES: [Format; 9] = [Format::Png, Format::Jpg, Format::Gif, Format::Tiff, Format::Bmp, Format::Emf, Format::Wmf, Format::Svg, Format::Pdf];

/// The part of the drawing and the choices of the type that a line asked for.
#[derive(Debug, Default, PartialEq)]
pub struct PictureParams {
    /// `--part`, the `scope` of `file.export`.
    pub scope: Option<&'static str>,
    /// `--shapes`, the chosen shapes; empty when not given.
    pub shapes: Vec<u32>,
    /// The keys of `file.export`'s `options`.
    pub options: Map<String, Value>,
    /// The pages and choices of a published PDF.
    pub pdf: PdfParams,
}

impl PictureParams {
    /// The choices that `sub` was given, each value checked as it is read; `None` when it was given none.
    pub(super) fn read(sub: &ArgMatches) -> Result<Option<PictureParams>, String> {
        let mut params = PictureParams { scope: part(sub)?, shapes: shapes(sub)?, options: Map::new(), pdf: PdfParams::read(sub)? };
        match (params.scope, params.shapes.is_empty()) {
            (Some("selection"), true) => return Err("--part selection needs --shapes: the IDs of the shapes".to_owned()),
            (scope, false) if scope != Some("selection") => return Err("--shapes is for --part selection".to_owned()),
            _ => {}
        }
        params.read_raster(sub)?;
        Ok((params != PictureParams::default()).then_some(params))
    }

    /// The choices of a raster picture that `sub` was given, into `options`.
    fn read_raster(&mut self, sub: &ArgMatches) -> Result<(), String> {
        if let Some(value) = one(sub, "size")? {
            self.options.insert("size".to_owned(), size(&value)?);
        }
        if let Some(value) = one(sub, "colors")? {
            self.options.insert("color_format".to_owned(), json!(color_format(&value)?));
        }
        for (id, key, words) in [("reduction", "color_reduction", &REDUCTION_WORDS[..]), ("compression", "compression", &COMPRESSION_WORDS[..])] {
            if let Some(value) = one(sub, id)? {
                self.options.insert(key.to_owned(), json!(word(id, &value, words)?));
            }
        }
        if let Some(value) = one(sub, "quality")? {
            self.options.insert("quality".to_owned(), json!(quality(&value)?));
        }
        match (flag(sub, "interlace")?, flag(sub, "no-interlace")?) {
            (true, true) => return Err("give --interlace or --no-interlace, not both".to_owned()),
            (true, false) => drop(self.options.insert("interlace".to_owned(), json!(true))),
            (false, true) => drop(self.options.insert("interlace".to_owned(), json!(false))),
            (false, false) => {}
        }
        if flag(sub, "progressive")? {
            self.options.insert("operation".to_owned(), json!("progressive"));
        }
        for (id, key) in [("background", "background"), ("transparent-color", "transparent_color")] {
            if let Some(value) = one(sub, id)? {
                self.options.insert(key.to_owned(), json!(color(id, value)?));
            }
        }
        if let Some(value) = one(sub, "rotate")? {
            self.options.insert("rotation".to_owned(), json!(word("rotate", &value, &ROTATE_WORDS)?));
        }
        if let Some(value) = one(sub, "flip")? {
            let way = word("flip", &value, &FLIP_WORDS)?;
            for (key, ways) in [("flip_horizontal", ["horizontal", "both"]), ("flip_vertical", ["vertical", "both"])] {
                if ways.contains(&way) {
                    self.options.insert(key.to_owned(), json!(true));
                }
            }
        }
        Ok(())
    }

    /// Whether `file.export` is asked for a page: chosen shapes take the page that holds them all, and all pages or a range take none.
    pub(crate) fn takes_page(&self) -> bool {
        self.scope != Some("selection") && !self.pdf.takes_own_pages()
    }

    /// The option of the line that named the first of these choices.
    pub(super) fn first_named(&self) -> &'static str {
        match (self.scope, self.options.iter().next()) {
            (Some(_), _) => "--part",
            _ if !self.pdf.is_empty() => self.pdf.first_named(),
            (None, Some((key, value))) => option_of(key, value),
            (None, None) => "--shapes",
        }
    }

    /// Refuses a choice that a picture of the type `format`, of the page `--page` counts, has not, before the drawing is read.
    pub(super) fn check(&self, format: Format, page: Option<usize>, transparent: bool) -> Result<(), String> {
        let name = format.name();
        if self.scope.is_some() && !PICTURES.contains(&format) {
            return Err(format!(
                "--part and --shapes are for a picture of a page or of shapes (PNG, JPG, GIF, TIFF, BMP, EMF, WMF, SVG or PDF): \
                 a .{name} file has no such choice"
            ));
        }
        for (key, value) in &self.options {
            let (types, words) = types_of(key);
            if !types.contains(&format) {
                return Err(format!("{} is for {words}: a .{name} file has no such choice", option_of(key, value)));
            }
        }
        self.check_words(format)?;
        self.pdf.check(format, self.scope, page)?;
        if transparent && format == Format::Pdf && self.pdf.publishes(self.scope) {
            return Err("--transparent is not for a published PDF, which is written with no paper".to_owned());
        }
        if transparent && self.options.contains_key("transparent_color") {
            return Err("--transparent and --transparent-color say two see-through colors: give one".to_owned());
        }
        Ok(())
    }

    /// Refuses a word of `--colors` or `--compression` that the type `format` does not have.
    fn check_words(&self, format: Format) -> Result<(), String> {
        if let Some(Value::String(color)) = self.options.get("color_format")
            && JPG_COLORS.contains(&color.as_str()) != (format == Format::Jpg)
        {
            let given = color_word(color);
            return Err(match format {
                Format::Jpg => format!("--colors {given} is not a color of a JPG: use rgb, ycc, gray or cmyk"),
                _ => format!("--colors {given} is not a color of a .{} file: use bilevel, 16, 256, high, true, gray16 or gray256", format.name()),
            });
        }
        if let Some(Value::String(compression)) = self.options.get("compression") {
            let (words, listed) = match format {
                Format::Bmp => (&["none", "rle"][..], "none or rle"),
                _ => (&COMPRESSION_WORDS[..6], "none, group3, packbits, group4, lzw or modified_huffman"),
            };
            if !words.contains(&compression.as_str()) {
                return Err(format!("--compression {compression} is not a compression of a .{} file: use {listed}", format.name()));
            }
        }
        Ok(())
    }

    /// Puts the choices into the parameters of `file.export`.
    pub(crate) fn put_into(&self, params: &mut Value) {
        if let Some(scope) = self.scope {
            params["scope"] = json!(scope);
        }
        if !self.shapes.is_empty() {
            params["shapes"] = json!(self.shapes);
        }
        if !self.options.is_empty() {
            params["options"] = Value::Object(self.options.clone());
        }
        self.pdf.put_into(params);
    }
}

/// The types that have the choice `key` of `file.export`'s `options`, and the words that name them.
fn types_of(key: &str) -> (&'static [Format], &'static str) {
    match key {
        "interlace" | "transparent_color" => (&[Format::Png, Format::Gif], "a PNG or a GIF"),
        "color_format" => (&[Format::Png, Format::Tiff, Format::Bmp, Format::Jpg], "a PNG, a TIFF, a BMP or a JPG"),
        "color_reduction" => (&[Format::Png, Format::Gif, Format::Tiff, Format::Bmp], "a PNG, a GIF, a TIFF or a BMP"),
        "compression" => (&[Format::Tiff, Format::Bmp], "a TIFF or a BMP"),
        "operation" | "quality" => (&[Format::Jpg], "a JPG"),
        _ => (&RASTER, "a raster picture (PNG, JPG, GIF, TIFF or BMP)"),
    }
}

/// The option of the line that gives `value` to the key `key`.
fn option_of(key: &str, value: &Value) -> &'static str {
    match key {
        "size" => "--size",
        "color_format" => "--colors",
        "color_reduction" => "--reduction",
        "compression" => "--compression",
        "quality" => "--quality",
        "interlace" if value == &json!(false) => "--no-interlace",
        "interlace" => "--interlace",
        "operation" => "--progressive",
        "background" => "--background",
        "transparent_color" => "--transparent-color",
        "rotation" => "--rotate",
        _ => "--flip",
    }
}

/// `value` if it is one of `words`.
fn word(id: &str, value: &str, words: &[&'static str]) -> Result<&'static str, String> {
    words
        .iter()
        .find(|word| **word == value)
        .copied()
        .ok_or_else(|| format!("--{id} must be one of {}, not `{}`", words.join(", "), shown(value, MOST_SHOWN)))
}

fn part(sub: &ArgMatches) -> Result<Option<&'static str>, String> {
    one(sub, "part")?.map(|value| word("part", &value, &PART_WORDS)).transpose()
}

/// The IDs of `--shapes`: whole numbers with commas between them.
fn shapes(sub: &ArgMatches) -> Result<Vec<u32>, String> {
    let Some(value) = one(sub, "shapes")? else { return Ok(Vec::new()) };
    ids(&value).ok_or_else(|| "--shapes must be shape IDs with commas between them, such as 1,4,7".to_owned())
}

/// The whole numbers of `list`, which has commas between them; `None` for any other text, and for more than [`MOST_SHAPES`].
fn ids(list: &str) -> Option<Vec<u32>> {
    let mut ids = Vec::new();
    for id in list.split(',') {
        if ids.len() >= MOST_SHAPES {
            return None;
        }
        ids.push(shape_id(id)?);
    }
    Some(ids)
}

/// The whole number that `id` is written as, digits alone; `None` for any other text and for a number past the largest `ID`.
fn shape_id(id: &str) -> Option<u32> {
    id.bytes().all(|b| b.is_ascii_digit()).then(|| id.parse::<u32>().ok()).flatten()
}

/// The engine's word for a word of `--colors`.
fn color_format(value: &str) -> Result<&'static str, String> {
    let word = word("colors", value, &COLOR_WORDS)?;
    Ok(match word {
        "16" => "color16",
        "256" => "color256",
        "high" => "high16",
        "true" => "true24",
        other => other,
    })
}

/// The word of `--colors` for the engine's `color`.
fn color_word(color: &str) -> &str {
    match color {
        "color16" => "16",
        "color256" => "256",
        "high16" => "high",
        "true24" => "true",
        other => other,
    }
}

fn quality(value: &str) -> Result<u8, String> {
    let quality = value.bytes().all(|b| b.is_ascii_digit()).then(|| value.parse::<u8>().ok()).flatten();
    quality.filter(|q| *q <= 100).ok_or_else(|| "--quality must be a whole number from 0 to 100".to_owned())
}

/// The value of `--size`: `WIDTHxHEIGHT`, in pixels or with `px`, `in` or `cm` after it.
fn size(value: &str) -> Result<Value, String> {
    let (width, height, unit) =
        sides(value).ok_or_else(|| "--size must be WIDTHxHEIGHT in pixels, or with in or cm: 800x600, 4x2in or 10x5cm".to_owned())?;
    Ok(json!({ "width": width, "height": height, "unit": unit }))
}

/// The width, the height and the unit that `value` names, each side a number above 0 and no infinity; `None` for any other text.
fn sides(value: &str) -> Option<(f64, f64, &'static str)> {
    let (value, unit) = ["px", "in", "cm"].into_iter().find_map(|unit| Some((value.strip_suffix(unit)?, unit))).unwrap_or((value, "px"));
    let (width, height) = value.split_once(['x', 'X'])?;
    let side = |text: &str| {
        let number = text.bytes().all(|b| b.is_ascii_digit() || b == b'.').then(|| text.parse::<f64>().ok()).flatten();
        number.filter(|n| n.is_finite() && *n > 0.0)
    };
    Some((side(width)?, side(height)?, unit))
}

/// A color as `#RRGGBB`.
fn color(id: &str, value: String) -> Result<String, String> {
    let digits = value.strip_prefix('#').is_some_and(|d| d.len() == 6 && d.bytes().all(|b| b.is_ascii_hexdigit()));
    if digits { Ok(value) } else { Err(format!("--{id} must be a color as #RRGGBB, such as #FFFFFF")) }
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft-cli/src/args/picture/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/apps/diacraft-cli/src/args/picture/kani_proofs.rs"]
mod kani_proofs;
