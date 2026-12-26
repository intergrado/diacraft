//! The geometry of a shape by the kind of its element: the outline the markup draws, or its master's where the shape's data says so.

use std::sync::Arc;

use diacraft_doc::Row;

use super::super::super::connectors;
use super::super::{Kindof, geometry_sections, rectangle};
use super::custom_shape::{CustomIn, custom_geometry};
use super::master_outline::{OfMaster, put_in_place};
use super::shape_state::ShapeRead;
use super::{
    CONNECT_ITEMS, FrameShows, connector_geometry, ellipse_geometry, glue_box, line_geometry, outline_boxed, poly_geometry, regular_polygon_geometry,
    rounding, units_of,
};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::values::names::Ns;

/// The geometry by kind.
pub(super) fn geometry_by_kind(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    let u = units_of(&state.sheet);
    state.work.u = u;
    let mut extra_glue: Vec<Arc<Row>> = Vec::new();
    let mut standard_glue = true;
    let mut has_connector_path = false;
    let mut boxed = glue_box(state.kind, state.attrs.peek(Ns::Draw, "kind"));
    let mut text_turn = None;
    let masters = state.work.of_master.as_ref().and_then(OfMaster::sections);
    match state.kind {
        Kindof::Rect => {
            rectangle(r, &mut *state.cx, &mut state.sheet)?;
            rounding(r, &mut state.attrs, &mut state.sheet)?;
        }
        Kindof::Ellipse | Kindof::Circle => ellipse_geometry(r, &mut state.attrs, &mut state.sheet, state.kind, (state.work.w, state.work.h), u)?,
        Kindof::Line => line_geometry(r, &mut state.sheet, state.work.w, u)?,
        Kindof::Polyline | Kindof::Polygon | Kindof::Path => {
            let sections = poly_geometry(r, &mut state.attrs, state.kind, &mut *state.pcx, (state.work.w, state.work.h))?;
            boxed = outline_boxed(&state.sheet, &sections, (state.work.w, state.work.h)).unwrap_or(boxed);
            if masters.is_none() {
                geometry_sections(r, sections, state.work.w, state.work.h, &mut state.sheet)?;
            }
        }
        Kindof::RegularPolygon => regular_polygon_geometry(r, &mut state.attrs, &mut state.sheet, &mut *state.pcx, (state.work.w, state.work.h))?,
        // A text frame has the rectangle, so that its style's fill and line draw.
        Kindof::Frame if matches!(state.shows, Some(FrameShows::Text(_))) => rectangle(r, &mut *state.cx, &mut state.sheet)?,
        Kindof::Custom => {
            let made = custom_geometry(
                r,
                CustomIn {
                    names: &mut *state.names,
                    cx: &mut *state.cx,
                    el: state.el,
                    sheet: &mut state.sheet,
                    size: (state.work.w, state.work.h, u),
                    pcx: &mut *state.pcx,
                    style: &state.style,
                    masters,
                },
            )?;
            state.object = state.object.or(made.object);
            extra_glue = made.glue;
            standard_glue = made.standard_glue;
            state.work.text_area = made.text_area;
            // An object the reader does not draw (a fontwork) keeps its text as the file has it.
            text_turn = made.object.is_none().then_some(made.text_turn);
        }
        Kindof::Connector => {
            if let Some(line) = state.work.line {
                has_connector_path = connector_geometry(r, &mut state.attrs, &mut state.sheet, &line, &mut *state.pcx, state.work.w, u)?;
                // DiaCraft may make the route again.
                state.sheet.sections.push(state.cx.shared.route_marker(r)?);
            }
            for (which, glue) in [(connectors::Which::Begin, state.work.ends[0]), (connectors::Which::End, state.work.ends[1])] {
                if let Some(glue) = glue {
                    // A `Connect` row: its fields and the two names it holds.
                    r.take_items(CONNECT_ITEMS)?;
                    state.sc.connects.push(connectors::connect(state.id, which, glue));
                }
            }
        }
        Kindof::Frame | Kindof::Group | Kindof::Object(_) => {}
    }
    if let Some(sections) = masters.filter(|_| state.kind != Kindof::Custom) {
        put_in_place(&mut state.sheet, sections);
    }
    state.work.extra_glue = extra_glue;
    state.work.standard_glue = standard_glue;
    state.work.has_connector_path = has_connector_path;
    state.work.boxed = boxed;
    state.work.text_turn = text_turn;
    Ok(())
}
