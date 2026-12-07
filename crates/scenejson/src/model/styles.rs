//! Direct native appearance and protection cells.
use super::cells::{put, text};
use crate::{ImportError, scene::Element, setting::Setting, work::Budget};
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
pub(super) fn colour<'a>(v: &'a Setting, default: &'a str, b: &mut Budget<'_>) -> Result<&'a str, ImportError> {
    match v {
        Setting::Missing => Ok(default),
        Setting::Text(s) if s == "transparent" || (s.len() == 7 && s.starts_with('#') && s.bytes().skip(1).all(|c| c.is_ascii_hexdigit())) => Ok(s),
        _ => {
            b.note("style_defaulted", "colour")?;
            Ok(default)
        }
    }
}
pub(super) fn apply(sheet: &mut Sheet, e: &Element, b: &mut Budget<'_>) -> Result<(), ImportError> {
    let stroke = colour(&e.stroke, "#000000", b)?;
    let fill = colour(&e.background, "transparent", b)?;
    text(&mut sheet.cells, "LineColor", if stroke == "transparent" { "#000000" } else { stroke }, b)?;
    text(&mut sheet.cells, "FillForegnd", if fill == "transparent" { "#FFFFFF" } else { fill }, b)?;
    put(&mut sheet.cells, "FillPattern", if fill == "transparent" { 0. } else { 1. }, None, b)?;
    let pattern = match choice(&e.stroke_style, "solid", &["solid", "dashed", "dotted"], b)? {
        "dashed" => 2.,
        "dotted" => 3.,
        _ => 1.,
    };
    put(&mut sheet.cells, "LinePattern", if stroke == "transparent" { 0. } else { pattern }, None, b)?;
    let width = number(&e.stroke_width, 1., 0., 10000., b)? / 96.;
    put(&mut sheet.cells, "LineWeight", width, Some("IN"), b)?;
    let trans = 1. - number(&e.opacity, 100., 0., 100., b)? / 100.;
    for name in ["LineColorTrans", "FillForegndTrans"] {
        put(&mut sheet.cells, name, if name == "LineColorTrans" && stroke == "transparent" { 1. } else { trans }, None, b)?;
    }
    if number(&e.roughness, 0., 0., 10., b)? > 0. {
        b.note("sketch_approximated", &e.id)?;
    }
    let fs = choice(&e.fill_style, "solid", &["solid", "hachure", "cross-hatch", "zigzag"], b)?;
    if fs != "solid" {
        b.note("fill_approximated", &e.id)?;
    }
    if let Some(g) = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Geometry") {
        put(&mut Arc::make_mut(g).cells, "NoFill", if fill == "transparent" { 1. } else { 0. }, None, b)?;
    }
    if e.locked {
        for name in ["LockMoveX", "LockMoveY", "LockWidth", "LockHeight", "LockRotate", "LockDelete", "LockTextEdit"] {
            put(&mut sheet.cells, name, 1., None, b)?;
        }
        b.note("lock_approximated", &e.id)?;
    }
    if let Some(link) = &e.link {
        let scheme = link.split(':').next().unwrap_or("").to_ascii_lowercase();
        if matches!(scheme.as_str(), "http" | "https" | "mailto") && !link.chars().any(char::is_control) {
            b.model(4096)?;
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
