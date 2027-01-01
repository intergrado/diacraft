//! The geometry of a custom shape: its `draw:enhanced-geometry`, read into the sections and the cells of its sheet.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{CellName, Row, Section, Sheet};

use super::super::super::custom::{self, TextArea};
use super::super::{Cx, PageCx, ShapeStyle, rectangle};
use super::{Units, ellipse_section, geometry_mirrors};
use crate::error::OdgError;
use crate::read::values::names::{Names, Ns};
use crate::read::{Reader, cost};

/// What reading a custom shape's geometry takes: its element and bindings, read context, sheet, size, page state and style.
pub(super) struct CustomIn<'a, 'c, 't> {
    pub(super) names: &'a mut Names<'t>,
    pub(super) cx: &'a mut Cx<'c>,
    pub(super) el: &'t El,
    pub(super) sheet: &'a mut Sheet,
    pub(super) size: (f64, f64, Units),
    pub(super) pcx: &'a mut PageCx,
    pub(super) style: &'a ShapeStyle,
    /// The sections that are its master's: the path of the element is not read when they are there.
    pub(super) masters: Option<&'a [Arc<Section>]>,
}

/// What a custom shape's geometry gave besides its sections.
pub(super) struct CustomMade {
    pub(super) glue: Vec<Arc<Row>>,
    pub(super) standard_glue: bool,
    pub(super) object: Option<&'static str>,
    /// `draw:text-rotate-angle` in degrees, as the file says it (0 when it says none): the shape's `TxtAngle` is made of it once the flips are known ([`super::text_turn`]).
    pub(super) text_turn: f64,
    /// The first rectangle of `draw:text-areas`.
    pub(super) text_area: Option<TextArea>,
}

/// The geometry of a custom shape: its `draw:enhanced-geometry`, read into the sheet's sections and cells.
pub(super) fn custom_geometry<'t>(
    r: &mut Reader,
    CustomIn { names, cx, el, sheet, size, pcx, style, masters }: CustomIn<'_, '_, 't>,
) -> Result<CustomMade, OdgError> {
    let (w, h, u) = size;
    let mut made = CustomMade { glue: Vec::new(), standard_glue: true, object: None, text_turn: 0.0, text_area: None };
    let mut eg = None;
    for child in el.elements() {
        let mark = names.enter(child);
        let is = names.is(child, Ns::Draw, "enhanced-geometry");
        names.leave(mark);
        if is {
            eg = Some(child);
            break;
        }
    }
    let Some(eg) = eg else {
        // A custom shape with no geometry at all is drawn as its frame's box.
        r.keep("shape_type");
        r.report.boxed_shapes = r.report.boxed_shapes.saturating_add(1);
        put_box(r, cx, sheet, masters)?;
        return Ok(made);
    };
    let has = style.patterns;
    let mark = names.enter(eg);
    let result = custom::read(r, custom::Geometry { names, eg, space_of: (w, h, u), budget: &mut pcx.budget, has, own_path: masters.is_none() });
    names.leave(mark);
    let custom = result?;
    if let Some(kind) = custom.object {
        r.keep(kind);
        made.object = Some(kind);
        sheet.sections.extend(masters.into_iter().flat_map(|sections| sections.iter().cloned()));
        // A flip of a fontwork is its mirrors, as any other custom shape's (the bullet on flips, item 1).
        geometry_mirrors(r, sheet, (custom.mirror_x, custom.mirror_y))?;
        return Ok(made);
    }
    made.glue = custom.glue;
    made.standard_glue = custom.standard_glue;
    if custom.as_box {
        put_box(r, cx, sheet, masters)?;
    } else if custom.ellipse {
        // (A shape whose outline is its master's makes none: the flag is set only where it has its own.)
        sheet.sections.push(Arc::new(ellipse_section(&mut r.forms, false, w, h, u)));
        r.take_cells(6)?;
        r.take_items(2)?;
    } else {
        sheet.sections.extend(masters.map_or(custom.sections, |sections| sections.to_vec()));
    }
    geometry_mirrors(r, sheet, (custom.mirror_x, custom.mirror_y))?;
    for (name, cell) in custom.text_block {
        sheet.cells.insert(CellName::new(name), cell);
    }
    made.text_turn = custom.text_turn;
    made.text_area = custom.area;
    if let Some(user) = custom.user {
        sheet.sections.push(Arc::new(user));
    }
    if let Some(controls) = custom.controls {
        r.take_items(cost::SECTION)?;
        sheet.sections.push(Arc::new(controls));
    }
    Ok(made)
}

/// The frame's box of a geometry that draws as it, or the sections that are the shape's master's.
fn put_box(r: &mut Reader, cx: &mut Cx<'_>, sheet: &mut Sheet, masters: Option<&[Arc<Section>]>) -> Result<(), OdgError> {
    match masters {
        Some(sections) => sheet.sections.extend(sections.iter().cloned()),
        None => rectangle(r, cx, sheet)?,
    }
    Ok(())
}
