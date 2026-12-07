//! Editable plain text and its native paragraph and character cells.
use super::{
    cells::{put, text},
    styles::{choice, number},
};
use crate::{ImportError, scene::Element, setting::Setting, work::Budget};
use diacraft_doc::{Row, Section, Shape, Text, TextPart};
use std::sync::Arc;
pub(super) fn font(e: &Element) -> Option<&'static str> {
    match &e.font_family {
        Setting::Missing => None,
        Setting::Number(1.) => Some("Virgil"),
        Setting::Number(2.) => Some("Helvetica"),
        Setting::Number(3.) => Some("Cascadia"),
        Setting::Number(5.) => Some("Excalifont"),
        Setting::Number(6.) => Some("Nunito"),
        Setting::Number(7.) => Some("Lilita One"),
        Setting::Number(8.) => Some("Comic Shanns"),
        Setting::Number(9.) => Some("Liberation Sans"),
        Setting::Number(10.) => Some("Assistant"),
        _ => None,
    }
}
pub(super) fn apply(shape: &mut Shape, e: &Element, b: &mut Budget<'_>) -> Result<(), ImportError> {
    if e.kind != "text" {
        return Ok(());
    }
    let content = match (&e.original_text, &e.text) {
        (Some(original), Some(saved)) if original != saved => {
            b.note("text_wrap_approximated", &e.id)?;
            saved.as_str()
        }
        (Some(original), _) => original.as_str(),
        (_, Some(saved)) => saved.as_str(),
        _ => "",
    };
    b.model(u64::try_from(content.len()).map_err(|_| ImportError::limit())?.saturating_mul(8) + 8192)?;
    let clean = sanitize(content);
    if clean != content {
        b.note("text_sanitized", &e.id)?;
    }
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(clean))], ..Default::default() }));
    let sheet = Arc::make_mut(&mut shape.sheet);
    for g in &mut sheet.sections {
        if g.name.as_str() == "Geometry" {
            let g = Arc::make_mut(g);
            put(&mut g.cells, "NoLine", 1., None, b)?;
            put(&mut g.cells, "NoFill", 1., None, b)?;
        }
    }
    let mut chars = Section::new("Character", None);
    let mut r = Row { ix: Some(0), ..Default::default() };
    let size = number(&e.font_size, 20., 1., 10000., b)? / 96.;
    put(&mut r.cells, "Size", size, Some("PT"), b)?;
    if let Some(f) = font(e) {
        text(&mut r.cells, "Font", f, b)?;
    }
    if font(e).is_none() && !matches!(e.font_family, Setting::Missing) {
        b.note("font_substituted", &e.id)?;
    }
    let colour = sheet.cells.get("LineColor").and_then(|c| c.value.as_ref()).map(|v| v.text()).unwrap_or("#000000");
    text(&mut r.cells, "Color", colour, b)?;
    let trans = sheet.cells.get("LineColorTrans").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.);
    put(&mut r.cells, "ColorTrans", trans, None, b)?;
    chars.rows.push(Arc::new(r));
    sheet.push_section(Arc::new(chars));
    let mut paras = Section::new("Paragraph", None);
    let mut r = Row { ix: Some(0), ..Default::default() };
    let align = match choice(&e.text_align, "left", &["left", "center", "right"], b)? {
        "center" => 1.,
        "right" => 2.,
        _ => 0.,
    };
    put(&mut r.cells, "HorzAlign", align, None, b)?;
    let lh = number(&e.line_height, 1.25, 0.1, 10., b)?;
    put(&mut r.cells, "SpLine", -lh, None, b)?;
    paras.rows.push(Arc::new(r));
    sheet.push_section(Arc::new(paras));
    let align = match choice(&e.vertical_align, "top", &["top", "middle", "bottom"], b)? {
        "middle" => 1.,
        "bottom" => 2.,
        _ => 0.,
    };
    put(&mut sheet.cells, "VerticalAlign", align, None, b)?;
    for n in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        put(&mut sheet.cells, n, 0., Some("IN"), b)?;
    }
    Ok(())
}
pub(super) fn sanitize(s: &str) -> String {
    s.chars().map(|c| if matches!(c, '\t' | '\n' | '\r') || c >= ' ' && c != '\u{fffe}' && c != '\u{ffff}' { c } else { '\u{fffd}' }).collect()
}
