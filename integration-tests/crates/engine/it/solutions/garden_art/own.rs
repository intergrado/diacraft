//! The six crops whose picture is a drawing of DiaCraft's own (`own/`), in the place of the download's: what the files hold, as layers of one look.
//!
//! A file is an `svg` of 100 by 100 for an inch, whose `path` elements stand from back to front with the colours they keep. Its data are absolute `M`, `L`, `C` and
//! `Z`. The icon of each is in `own/icons.tsv`, as the base64 text of a PNG that the master holds.

use diacraft_doc::Shape;

use super::{cell, check_frame, formula_of};

/// The crops with the text of their files.
const DRAWN: [(&str, &str); 6] = [
    ("Blue Lake Bean", include_str!("own/blue-lake-bean.svg")),
    ("Dill", include_str!("own/dill.svg")),
    ("Lemon Drop Pepper", include_str!("own/lemon-drop-pepper.svg")),
    ("Purple Pod Bean", include_str!("own/purple-pod-bean.svg")),
    ("Siling Labuyo Pepper", include_str!("own/siling-labuyo-pepper.svg")),
    ("Wax Bean", include_str!("own/wax-bean.svg")),
];

const ICONS: &str = include_str!("own/icons.tsv");

/// The side of a drawing, in the units of its file.
const SIDE: f64 = 100.0;

/// The comment and the prompt's credit of a crop with a drawing of ours.
pub const COMMENT: &str = "Drawn for DiaCraft · MIT OR Apache-2.0";
pub const CREDIT: &str = "DiaCraft";

/// Paths of one look: member `Art n` of a plant.
pub struct Layer {
    /// The colours of the fill and of the line, `#rrggbb`.
    pub fill: Option<String>,
    pub line: Option<String>,
    /// The width of the line as a share of the plant's.
    pub width: f64,
    pub paths: Vec<Vec<Step>>,
}

/// A step of a path in shares of the box, y up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Move([f64; 2]),
    Line([f64; 2]),
    /// The end, then the two control points.
    Cubic([f64; 6]),
}

/// The names of the six crops.
pub fn names() -> impl Iterator<Item = &'static str> {
    DRAWN.iter().map(|(name, _)| *name)
}

/// Whether the picture of the crop `name` is DiaCraft's own.
pub fn is_drawn(name: &str) -> bool {
    names().any(|drawn| drawn == name)
}

/// The art of a crop with a picture of DiaCraft's own: its layers in the frame of the art, with curves as curves and lines as thick at any size.
pub fn check(art: &[&Shape], name: &str) {
    let layers = layers(name).unwrap().unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(art.len(), layers.len(), "{name}: a member for each layer");
    for ((at, member), layer) in art.iter().enumerate().zip(&layers) {
        assert_eq!(member.name.as_deref(), Some(format!("Art {}", at + 1).as_str()), "{name}");
        let share = |side: &str| format!("GUARD(Sheet.5!{side}*IF(Sheet.5!Prop.Spacing>0,0.6,1))");
        check_frame(member, name, "GUARD(Sheet.5!Width*0.5)", "GUARD(Sheet.5!Height*0.5)", &share("Width"), &share("Height"));
        let geometry: Vec<_> = member.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
        assert_eq!(geometry.len(), layer.paths.len(), "{name}: a section for each path");
        for (part, path) in geometry.iter().zip(&layer.paths) {
            assert_eq!(part.rows.len(), path.len(), "{name}: a row for each step");
        }
        assert_eq!(cell(member, "FillPattern"), if layer.fill.is_some() { "1" } else { "0" }, "{name}");
        if layer.line.is_some() {
            assert_eq!(formula_of(member, "LineWeight"), format!("Width*{}*ThePage!PageScale/ThePage!DrawingScale", layer.width), "{name}");
        }
    }
}

/// The layers of the drawing of the crop `name`, if it has one.
pub fn layers(name: &str) -> Option<Result<Vec<Layer>, String>> {
    DRAWN.iter().find(|(held, _)| *held == name).map(|(_, text)| read(text))
}

/// The icon of the crop `name`.
pub fn icon(name: &str) -> Result<&'static str, String> {
    ICONS
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .find(|(held, _)| *held == name)
        .map(|(_, icon)| icon)
        .ok_or_else(|| format!("{name}: no icon"))
}

/// Reads a file. A path joins the layer before it where both have one look and nothing is filled, so that no area cuts a hole in another.
fn read(text: &str) -> Result<Vec<Layer>, String> {
    let mut layers: Vec<Layer> = Vec::new();
    for element in text.split("<path ").skip(1) {
        let element = element.split('>').next().unwrap_or_default();
        let value = |name: &str| element.split_once(&format!("{name}=\"")).and_then(|(_, rest)| rest.split('"').next());
        let paint = |name: &str| value(name).filter(|paint| *paint != "none").map(str::to_owned);
        let (fill, line) = (paint(" fill"), paint(" stroke"));
        let width = value(" stroke-width").map_or(Ok(SIDE / 100.0), str::parse::<f64>).map_err(|e| format!("a stroke's width: {e}"))? / SIDE;
        let path = steps(value("d").ok_or("a path with no data")?, fill.is_some())?;
        match layers.last_mut() {
            Some(last) if last.fill.is_none() && fill.is_none() && last.line == line && last.width.to_bits() == width.to_bits() => {
                last.paths.push(path)
            }
            _ => layers.push(Layer { fill, line, width, paths: vec![path] }),
        }
    }
    if layers.is_empty() { Err("a drawing with no path".to_owned()) } else { Ok(layers) }
}

/// The steps of path data. A filled path ends with a line on its start.
fn steps(data: &str, filled: bool) -> Result<Vec<Step>, String> {
    let mut out: Vec<Step> = Vec::new();
    let mut start = [0.0, 0.0];
    let mut at = start;
    let shares = |p: &[f64]| [tidy(p[0] / SIDE), tidy(1.0 - p[1] / SIDE)];
    for part in data.split_inclusive(|c: char| c.is_ascii_alphabetic()).collect::<Vec<_>>().windows(2) {
        let command = part[0].chars().last().unwrap_or(' ');
        let numbers: Vec<f64> = part[1]
            .trim_end_matches(|c: char| c.is_ascii_alphabetic())
            .split_ascii_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map_err(|e| format!("path data: {e}"))?;
        match command {
            'M' if numbers.len() == 2 => {
                start = shares(&numbers);
                at = start;
                out.push(Step::Move(start));
            }
            'L' if numbers.len().is_multiple_of(2) => {
                for point in numbers.chunks(2) {
                    at = shares(point);
                    out.push(Step::Line(at));
                }
            }
            'C' if numbers.len().is_multiple_of(6) => {
                for curve in numbers.chunks(6) {
                    let ([a, b], [c, d]) = (shares(&curve[..2]), shares(&curve[2..4]));
                    at = shares(&curve[4..]);
                    out.push(Step::Cubic([at[0], at[1], a, b, c, d]));
                }
            }
            other => return Err(format!("path data: `{other}` with {} numbers", numbers.len())),
        }
    }
    if data.trim_end().ends_with('Z') && (at != start || (filled && !matches!(out.last(), Some(Step::Line(_))))) {
        out.push(Step::Line(start));
    }
    Ok(out)
}

/// A share with five decimals.
fn tidy(n: f64) -> f64 {
    (n * 1e5).round() / 1e5
}
