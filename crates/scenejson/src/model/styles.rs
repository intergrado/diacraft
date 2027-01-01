//! Direct native appearance and protection cells.
use super::{
    cells::{put, text},
    price::{ROW, SECTION},
    sketch,
};
use crate::{
    ImportError, paint,
    scene::Element,
    setting::Setting,
    tables::{self, Dash},
    work::Budget,
};
use diacraft_color::Rgba;
use diacraft_doc::{Row, Section, Sheet};
use std::sync::Arc;
pub(super) fn number(v: &Setting, default: f64, min: f64, max: f64, b: &mut Budget<'_>) -> Result<f64, ImportError> {
    match v {
        Setting::Missing => Ok(default),
        Setting::Number(n) if n.is_finite() && *n >= min && *n <= max => Ok(*n),
        _ => {
            b.note("style_defaulted", "appearance value")?;
            Ok(default)
        }
    }
}
pub(super) fn choice<'a>(v: &'a Setting, default: &'a str, allowed: &[&str], b: &mut Budget<'_>) -> Result<&'a str, ImportError> {
    match v {
        Setting::Missing => Ok(default),
        Setting::Text(s) if allowed.contains(&s.as_str()) => Ok(s),
        _ => {
            b.note("style_defaulted", "appearance value")?;
            Ok(default)
        }
    }
}
/// A colour setting: `default` when the file leaves it out or writes it empty, and when it is no colour, which is counted.
pub(super) fn colour(v: &Setting, default: Rgba, b: &mut Budget<'_>) -> Result<Rgba, ImportError> {
    let read = match v {
        Setting::Missing | Setting::Null => return Ok(default),
        Setting::Text(s) if s.is_empty() => return Ok(default),
        Setting::Text(s) => paint::parse(s),
        _ => None,
    };
    match read {
        Some(colour) => Ok(colour),
        None => {
            b.note("style_defaulted", "colour")?;
            Ok(default)
        }
    }
}
/// The pattern a fill opens as: none for a clear colour, solid, or the hatch of the element's `fillStyle` over a clear ground. A frame's `fillStyle` is not
/// read, as none of its other fields is.
fn fill_pattern(sheet: &mut Sheet, e: &Element, fill: Rgba, b: &mut Budget<'_>) -> Result<(), ImportError> {
    let style = if paint::is_frame(&e.kind) { "solid" } else { choice(&e.fill_style, "solid", &["solid", "hachure", "cross-hatch", "zigzag"], b)? };
    // The marks of a hatch lie in the element's colour; the source editor shows what lies behind between them. There is nothing to hatch behind a clear colour,
    // nor on a shape that is not filled.
    let hatch = match style {
        "hachure" | "zigzag" => Some(2.),
        "cross-hatch" => Some(4.),
        _ => None,
    };
    let hatch = hatch.filter(|_| may_fill(e) && paint::shows(fill));
    put(&mut sheet.cells, "FillPattern", if paint::shows(fill) { hatch.unwrap_or(1.) } else { 0. }, None, b)?;
    if hatch.is_some() {
        text(&mut sheet.cells, "FillBkgnd", "#FFFFFF", b)?;
        put(&mut sheet.cells, "FillBkgndTrans", 1., None, b)?;
        if style == "zigzag" {
            b.note("fill_approximated", &e.id)?;
        }
    }
    Ok(())
}

/// Whether the source editor draws an element of `kind` in its hand-drawn look:
/// it draws text and pictures as they are, and a freehand stroke as its own outline.
fn by_hand(kind: &str) -> bool {
    !matches!(kind, "text" | "image" | "freedraw")
}

/// Whether an element's background colour has something to fill: a text and a picture have no fill, and a line or a stroke only when it closes.
fn may_fill(e: &Element) -> bool {
    match e.kind.as_str() {
        "text" | "image" | "arrow" => false,
        "line" | "freedraw" => super::freehand::closed(e),
        _ => true,
    }
}

pub(super) fn apply(sheet: &mut Sheet, e: &Element, b: &mut Budget<'_>) -> Result<(), ImportError> {
    // A frame is drawn in the source editor's fixed style: none of its own stroke and fill fields is read.
    let frame = paint::is_frame(&e.kind);
    let (stroke, fill) =
        if frame { (paint::FRAME, Rgba::TRANSPARENT) } else { (colour(&e.stroke, paint::STROKE, b)?, colour(&e.background, Rgba::TRANSPARENT, b)?) };
    text(&mut sheet.cells, "LineColor", &if paint::shows(stroke) { paint::cell_text(stroke) } else { "#000000".to_owned() }, b)?;
    text(&mut sheet.cells, "FillForegnd", &if paint::shows(fill) { paint::cell_text(fill) } else { "#FFFFFF".to_owned() }, b)?;
    fill_pattern(sheet, e, fill, b)?;
    let pattern = if frame { 1. } else { Dash::called(choice(&e.stroke_style, "solid", &Dash::NAMES, b)?).pattern(paint::stroke_px(e)) };
    put(&mut sheet.cells, "LinePattern", if paint::shows(stroke) { pattern } else { 0. }, None, b)?;
    if !frame {
        // Counted when it is no width at all; the width drawn is `line_px`'s.
        number(&e.stroke_width, 0., 0., tables::WIDEST_STROKE, b)?;
    }
    put(&mut sheet.cells, "LineWeight", paint::line_px(e) / 96., Some("IN"), b)?;
    // A colour's own alpha multiplies the element's opacity. A stroke that shows nothing is wholly transparent, which hides its text too.
    let opacity = number(&e.opacity, 100., 0., 100., b)? / 100.;
    put(&mut sheet.cells, "LineColorTrans", if paint::shows(stroke) { 1. - opacity * paint::alpha(stroke) } else { 1. }, None, b)?;
    put(&mut sheet.cells, "FillForegndTrans", 1. - opacity * if paint::shows(fill) { paint::alpha(fill) } else { 1. }, None, b)?;
    if !frame {
        // An element that leaves `roughness` out is drawn with the source editor's default, 1. It is read, and counted when it is unreadable, for every element;
        // the sketch it asks for is given only where the editor draws one.
        let roughness = number(&e.roughness, 1., 0., 10., b)?;
        if roughness > 0. && by_hand(&e.kind) {
            // A sketch moves points of the painted paths alone: the outline, and the outline of the fill.
            let painted = [paint::shows(stroke), may_fill(e) && paint::shows(fill)];
            let paths = if opacity > 0. { painted.into_iter().map(u64::from).sum() } else { 0 };
            sketch::apply(sheet, e, roughness, paths, b)?;
        }
    }
    if let Some(g) = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Geometry") {
        put(&mut Arc::make_mut(g).cells, "NoFill", if paint::shows(fill) { 0. } else { 1. }, None, b)?;
    }
    if e.locked {
        // As a locked draw.io shape is: every lock, selection included, since the source editor cannot select a locked element either.
        for name in ["LockMoveX", "LockMoveY", "LockWidth", "LockHeight", "LockRotate", "LockDelete", "LockTextEdit", "LockSelect"] {
            put(&mut sheet.cells, name, 1., None, b)?;
        }
    }
    if let Some(link) = &e.link {
        if paint::is_followed(link) {
            b.model(SECTION + ROW)?;
            let mut s = Section::new("Hyperlink", None);
            let mut r = Row { ix: Some(0), ..Default::default() };
            text(&mut r.cells, "Address", link, b)?;
            s.rows.push(Arc::new(r));
            sheet.push_section(Arc::new(s));
        } else {
            b.note("link_dropped", &e.id)?;
        }
    }
    Ok(())
}
