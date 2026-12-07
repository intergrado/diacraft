//! Native box-relative outlines; no source geometry is retained beside cells.
use super::cells::{formula, put};
use crate::{
    ImportError,
    geom::{PageTransform, Point},
    scene::Element,
    work::Budget,
};
use diacraft_doc::{Links, Row, Section, Shape, ShapeType, Sheet, Text, TextPart};
use std::sync::Arc;

pub(super) fn build(e: &Element, id: u32, place: &PageTransform, budget: &mut Budget<'_>) -> Result<Shape, ImportError> {
    budget.model(8192)?;
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Shape;
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Default::default() };
    let w = e.width / 96.0;
    let h = e.height / 96.0;
    let centre = place.map(Point { x: e.x + e.width * 0.5, y: e.y + e.height * 0.5 })?;
    for (name, n) in [("PinX", centre.x), ("PinY", centre.y), ("Width", w), ("Height", h)] {
        put(&mut sheet.cells, name, n, Some("IN"), budget)?;
    }
    put(&mut sheet.cells, "Angle", -e.angle, Some("DEG"), budget)?;
    formula(&mut sheet.cells, "LocPinX", "Width*0.5", w * 0.5, budget)?;
    formula(&mut sheet.cells, "LocPinY", "Height*0.5", h * 0.5, budget)?;
    let mut section = Section::new("Geometry", Some(0));
    budget.model(2048)?;
    put(&mut section.cells, "NoFill", 1.0, None, budget)?;
    match e.kind.as_str() {
        "ellipse" => ellipse(&mut section, w, h, budget)?,
        "diamond" => polygon(&mut section, &[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5), (0.5, 0.0)], w, h, budget)?,
        _ => polygon(&mut section, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)], w, h, budget)?,
    }
    sheet.push_section(Arc::new(section));
    if matches!(e.kind.as_str(), "rectangle" | "diamond") && matches!(e.roundness, crate::setting::Setting::Object) {
        budget.note("curve_approximated", &e.id)?;
    }
    if super::frames::is_frame(&e.kind) {
        budget.model(8192 + u64::try_from(e.name.as_deref().unwrap_or("Frame").len()).map_err(|_| ImportError::limit())?.saturating_mul(8))?;
        let original = e.name.as_deref().unwrap_or("Frame");
        let clean = super::text::sanitize(original);
        if clean != original {
            budget.note("text_sanitized", &e.id)?;
        }
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(clean))], ..Default::default() }));
    } else if !matches!(e.kind.as_str(), "rectangle" | "ellipse" | "diamond" | "text" | "freedraw" | "line" | "image") {
        budget.note("element_approximated", &e.kind)?;
        let source = e.text.as_deref().or(e.original_text.as_deref()).unwrap_or("");
        budget.model(8192 + u64::try_from(source.len()).map_err(|_| ImportError::limit())?.saturating_mul(8))?;
        let clean = super::text::sanitize(source);
        if clean != source {
            budget.note("text_sanitized", &e.id)?;
        }
        shape.text = Some(Arc::new(Text {
            parts: vec![TextPart::Chars(Arc::from(format!(
                "{}{}{}",
                super::text::sanitize(&e.kind),
                if clean.is_empty() { "" } else { "\n" },
                clean
            )))],
            ..Default::default()
        }));
    }
    super::styles::apply(&mut sheet, e, budget)?;
    shape.sheet = Arc::new(sheet);
    super::text::apply(&mut shape, e, budget)?;
    Ok(shape)
}
fn polygon(section: &mut Section, points: &[(f64, f64)], w: f64, h: f64, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    for (at, &(x, y)) in points.iter().enumerate() {
        budget.model(2048)?;
        let mut row = Row {
            ix: Some(u32::try_from(at).map_err(|_| ImportError::limit())?),
            row_type: Some(Arc::from(if at == 0 { "MoveTo" } else { "LineTo" })),
            ..Default::default()
        };
        formula(&mut row.cells, "X", &format!("Width*{x}"), w * x, budget)?;
        formula(&mut row.cells, "Y", &format!("Height*{y}"), h * y, budget)?;
        section.rows.push(Arc::new(row));
    }
    Ok(())
}
pub(super) fn ellipse(section: &mut Section, w: f64, h: f64, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    budget.model(2048)?;
    let mut row = Row { ix: Some(0), row_type: Some(Arc::from("Ellipse")), ..Default::default() };
    for (name, source, n) in [
        ("X", "Width*0.5", w * 0.5),
        ("Y", "Height*0.5", h * 0.5),
        ("A", "Width", w),
        ("B", "Height*0.5", h * 0.5),
        ("C", "Width*0.5", w * 0.5),
        ("D", "Height", h),
    ] {
        formula(&mut row.cells, name, source, n, budget)?;
    }
    section.rows.push(Arc::new(row));
    Ok(())
}
