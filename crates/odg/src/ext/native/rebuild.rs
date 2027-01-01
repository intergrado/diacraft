//! The phases of the sheet the reader rebuilds from what was written natively: frame and kind, style cells, display forms, layer, text rows, connection rows and the User section.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, FormulaSlot, Row, Section, SectionKey, Shape, Sheet, empty_text_as_read, route_row};

use super::{
    Frame, Native, SEGMENT_MADE, constant_near, expected_pin, formula_is, markup_says_all, plain_number, put_display, unlike, unlike_section,
    zero_rides,
};
use crate::ext::connects::EndGlue;
use crate::ext::line_cells::{FROM_THE_ENDS, is_from_the_ends};
use crate::read::elements::connectors::route_marker;
use crate::read::styling::words::is_given;
use crate::write::markup;

/// A cell of the frame's builder: the model's own where the reader gives it, and one unlike the model's where the reader gives another.
fn keep_cell(m: &Sheet, p: &mut Sheet, name: &str, ok: bool) {
    let name = CellName::new(name);
    match m.cells.get(&name) {
        Some(c) if ok => {
            p.cells.insert(name, c.clone());
        }
        // The reader rebuilds the cell and the model's is not what it gives: the reader's form is another cell, so that the model's is written.
        _ => {
            let label = name.as_str().to_owned();
            p.cells.insert(name, unlike(&label));
        }
    }
}

/// Frame and kind: the cells the reader gives the frame written, and the frame's cells the model lacks or holds another value for.
pub(super) fn put_frame(shape: &Shape, m: &Sheet, n: &Native<'_>, p: &mut Sheet) {
    match n.frame {
        Frame::TwoD { cx, cy, w, h, angle, flip } => {
            let pin = |name: &str| m.cells.get(name);
            // A pin whose saved place is not the middle its formula says: the place is carried with its size, by which the reader knows that the number stands (`tier3::old_middle`).
            let old_x = crate::ext::tier3::old_middle(m, "LocPinX", "Width", w).is_some();
            let old_y = crate::ext::tier3::old_middle(m, "LocPinY", "Height", h).is_some();
            keep_cell(m, p, "Width", !old_x && constant_near(pin("Width"), w));
            keep_cell(m, p, "Height", !old_y && constant_near(pin("Height"), h));
            // A place that is half the size is what the reader gives, unless the model's size is not the one the markup says (a 3-D scene turned, written in the box LibreOffice fits it into): the
            // cached half of the box is then not the model's.
            let off = |name: &str, said: f64| pin(name).and_then(|c| c.value.as_ref()?.number()).is_some_and(|v| !markup::lengths::same(v, said));
            keep_cell(m, p, "LocPinX", !old_x && !off("Width", w) && formula_is(pin("LocPinX"), "Width*0.5"));
            keep_cell(m, p, "LocPinY", !old_y && !off("Height", h) && formula_is(pin("LocPinY"), "Height*0.5"));
            // The pin is what the reader gives: the markup's edge plus the place the shape carries, by the map of the turn and the mirrors the markup has, when the
            // reader derives it (`tier3::derive_pins`, `tier3::derive_turned`), and the centre otherwise; a pin that is what the reader gives is not carried.
            let (px, py) = expected_pin(m, (cx, cy), (w, h), angle, flip);
            keep_cell(m, p, "PinX", constant_near(pin("PinX"), px));
            keep_cell(m, p, "PinY", constant_near(pin("PinY"), py));
            // `Angle`, `FlipX` and `FlipY` are written only when they are not 0: the constant 0 is the default the reader gives a cell
            // it leaves out. A shape the writer wrote turned (`draw:transform`) or mirrored has the cell the reader gives it: the turn, and 1. A cell that
            // is not the number written is the model's alone (a turn of more than a half turn is written as the turn it is, the other way round).
            let written = [("Angle", angle), ("FlipX", f64::from(u8::from(flip.0))), ("FlipY", f64::from(u8::from(flip.1)))];
            for (name, value) in written {
                if value != 0.0 {
                    keep_cell(m, p, name, constant_near(m.cells.get(name), value));
                    continue;
                }
                // Nothing written: a cell that is the constant 0 is the default the reader gives. Any other cell is not in the rebuild, so it is the model's alone and
                // is carried (the reader would have none), and so is a 0 that has to come back as a cell (`zero_rides`).
                if let Some(c) = m.cells.get(name)
                    && constant_near(Some(c), 0.0)
                    && !zero_rides(shape, c)
                {
                    p.cells.insert(CellName::new(name), c.clone());
                }
            }
        }
        Frame::OneD => {
            let pin = |name: &str| m.cells.get(name);
            // The reader gives an end on a point of a shape the formula of that point, and any other glued end none: another formula is the drawing's.
            let end = |name: &str, glued: Option<EndGlue>| glued.is_some_and(|glue| glue.gives_cell(pin(name))) || plain_number(pin(name));
            keep_cell(m, p, "BeginX", end("BeginX", n.glued[0]));
            keep_cell(m, p, "BeginY", end("BeginY", n.glued[0]));
            keep_cell(m, p, "EndX", end("EndX", n.glued[1]));
            keep_cell(m, p, "EndY", end("EndY", n.glued[1]));
            // The rest of the frame is the reader's where the ends say it. A shape whose own `Width` or `Height` is another holds another local pin under the reader's formula, which is carried.
            for name in FROM_THE_ENDS {
                keep_cell(m, p, name, is_from_the_ends(m, name));
            }
        }
        Frame::Segment => {
            // Every frame cell of the model is carried, and none is the reader's: a cell the reader makes of the polyline's box and the model lacks is said gone, and a cell the reader does not
            // make and the model lacks is nothing to say.
            for name in crate::write::elements::own::POSE_CELLS {
                if SEGMENT_MADE.contains(&name) || m.cells.contains_key(name) {
                    p.cells.insert(CellName::new(name), unlike(name));
                }
            }
        }
    }
}

/// The style cells written natively: each reads back as written, and **one with a formula, or an inherited one (`F="Inh"`), as the constant it was worked out to** (its attribute says the value, so
/// what the cell holds beside it is carried). One that the reader leaves out is none of them, and the shape's is carried.
pub(super) fn put_style_cells(m: &Sheet, n: &Native<'_>, p: &mut Sheet) {
    for name in n.style.iter().filter(|name| n.display.is_none_or(|display| !display.left_out.contains(name))) {
        if let Some(c) = m.cells.get(*name) {
            let read = if matches!(c.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit) {
                Cell { value: c.value.clone(), unit: c.unit.clone(), ..Cell::default() }
            } else {
                c.clone()
            };
            p.cells.insert(CellName::new(name), read);
        }
    }
}

/// The cells and sections the reader makes from the display forms written: where the model holds the cell as the reader gives it, it is the cell above; otherwise the reader's cell is
/// another than the model's, and the model's is carried against it (or taken out, when the model has none).
pub(super) fn put_display_forms(m: &Sheet, n: &Native<'_>, p: &mut Sheet) {
    if let Some(display) = n.display {
        put_display(p, display);
        put_block(p, m, &display.given);
        // A colour written natively that the reader gives back in another form (`fx::display_of`) is the reader's cell here, so that the model's is carried against it.
        for (name, read) in &display.native {
            if matches!(*name, "FillForegnd" | "LineColor" | "ShdwForegnd")
                && let Some(read) = read
                && p.cells.contains_key(*name)
            {
                p.cells.insert(CellName::new(name), read.clone());
            }
        }
    }
    if n.connector {
        // The route kind is the reader's, from the file's own `draw:type`. (The triggers of the ends are the model's alone: the reader makes none.)
        put_route(p, m, n.route);
    }
}

/// The route kind cells of a connector the reader rebuilds from the `draw:type` written (`route`, the numbers the type gives them, `None` when the cells are taken as the
/// model holds them): a cell of the model that is another number is carried against the reader's. The reader gives a connector both cells, so a cell the model lacks is carried as gone: a
/// model may hold one of the two, or neither, as a drawn line that is glued does.
fn put_route(p: &mut Sheet, m: &Sheet, route: Option<(f64, f64)>) {
    let kinds = [("ShapeRouteStyle", route.map(|r| r.0)), ("ConLineRouteExt", route.map(|r| r.1))];
    for (name, written) in kinds {
        match (m.cells.get(name), written) {
            (Some(c), _) => {
                let reproduced = written.is_none_or(|w| constant_near(Some(c), w));
                p.cells.insert(CellName::new(name), if reproduced { c.clone() } else { unlike(name) });
            }
            (None, Some(w)) => {
                if let Some(value) = diacraft_doc::Value::from_number(w) {
                    p.cells.insert(CellName::new(name), Cell::constant(value));
                }
            }
            (None, None) => {}
        }
    }
}

/// The cells of the block of the shape's words that the reader makes of the markup, whose formulas tell them from others: the model's own where it holds that formula.
fn put_block(p: &mut Sheet, m: &Sheet, given: &[(&'static str, String)]) {
    for (name, text) in given {
        let held = m.cells.get(*name).filter(|cell| is_given(Some(cell), Some(text)));
        if !p.cells.contains_key(*name) {
            p.cells.insert(CellName::new(name), held.cloned().unwrap_or_else(|| unlike(name)));
        }
    }
}

/// The layer: what the reader makes of the `draw:layer` written (a row of the page's layers, as text), which the model's `LayerMember` is when it says the same.
pub(super) fn put_layer(n: &Native<'_>, p: &mut Sheet) {
    if let Some(row) = n.layer {
        let reads = Cell::constant(diacraft_doc::Value::from_text(&row.to_string()));
        p.cells.insert(CellName::new("LayerMember"), reads);
    }
}

/// A text the file says whole: its rows are what the reader gives back (modulo the `IX`es it numbers anew). A size of 0 is written as the least the file takes, which the
/// reader gives back: the `Character` rows ride in tier 2, with the 0. **A shape with no text whose kept empty paragraph says its rows** has them back as they are, and no field. Once they are edited
/// the reader still makes that paragraph's, so each of the two sections is carried, or said to be gone.
pub(super) fn put_text_rows(shape: &Shape, n: &Native<'_>, p: &mut Sheet) {
    if !n.text_native && empty_text_as_read(shape) == Some(false) {
        for name in ["Character", "Paragraph"] {
            p.sections.push(Arc::new(unlike_section(&SectionKey::new(name, None))));
        }
    }
    if n.text_native {
        let given = |name: &str| matches!(name, "Paragraph" | "Character") || (name == "Field" && shape.text.is_some());
        for s in shape.sheet.sections.iter().filter(|s| given(s.name.as_str())) {
            if crate::write::paragraphs::runs::zero_size_in(s) {
                p.sections.push(Arc::new(unlike_section(&SectionKey::new(s.name.as_str(), s.ix))));
            } else {
                p.sections.push(Arc::clone(s));
            }
        }
    }
}

/// The reader gives every shape it reads the four standard rows, a line and a connector included: a model that holds no `Connection` section has it
/// gone, whatever its frame (a segment with none came back with four, and the check after the save named them).
pub(super) fn put_connection_rows(m: &Sheet, n: &Native<'_>, p: &mut Sheet) {
    let connection_key = SectionKey::new("Connection", None);
    match m.sections.iter().find(|s| s.name.as_str() == "Connection") {
        Some(s) if n.connection && markup_says_all(s) => p.sections.push(Arc::clone(s)),
        _ => p.sections.push(Arc::new(unlike_section(&connection_key))),
    }
}

/// The `User` section the reader rebuilds: a connector's `DiaCraftRoute` row (the model's own, which marks a route the router may route again), then the title and the description
/// written natively, each as the row the files hold. A connector that lacks the marker is tier 2, and so is one whose words stand in the middle of its box (the reader gives a connector with
/// DiaCraft's data the plain marker, [`route_row::words_in_box`]); so is a section that holds any other row, a row of another form, and a
/// section with cells of its own: the delta against the section rebuilt carries it whole, and a model that holds none of the rows the reader makes has them taken away (`Gone`).
pub(super) fn put_user_section(m: &Sheet, n: &Native<'_>, p: &mut Sheet) {
    let user_key = SectionKey::new("User", None);
    let model_user = m.sections.iter().find(|s| s.name.as_str() == "User");
    let marker: Option<Vec<Arc<Row>>> = if n.connector || n.object {
        let name = if n.connector { route_row::ROW } else { "ODFObject" };
        let in_box = n.connector && route_row::words_in_box(m);
        let rebuilt = |row: &Arc<Row>| if in_box { plain_marker() } else { Arc::clone(row) };
        model_user.map(|s| s.rows.iter().filter(|r| r.name.as_deref() == Some(name)).map(rebuilt).collect()).filter(|rows: &Vec<_>| !rows.is_empty())
    } else {
        Some(Vec::new())
    };
    let alt_rows: Vec<Arc<Row>> = n
        .alt
        .into_iter()
        .flat_map(|(title, description)| [(diacraft_doc::alt_text::TITLE_ROW, title), (diacraft_doc::alt_text::DESCRIPTION_ROW, description)])
        .filter(|(_, text)| !text.is_empty())
        .map(|(name, text)| Arc::new(diacraft_doc::alt_text::standard_row(name, text)))
        .collect();
    match marker {
        Some(rows) if rows.is_empty() && alt_rows.is_empty() => {}
        Some(rows) => {
            let mut section = Section::new("User", None);
            section.rows = rows.into_iter().chain(alt_rows).collect();
            p.sections.push(Arc::new(section));
        }
        None => p.sections.push(Arc::new(unlike_section(&user_key))),
    }
}

/// The marker row that the reader gives a connector with DiaCraft's data.
fn plain_marker() -> Arc<Row> {
    let section = route_marker(false);
    section.rows.iter().next().cloned().unwrap_or_default()
}
