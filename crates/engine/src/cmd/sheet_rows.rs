//! The rows and sections of a ShapeSheet: `sheet.add_row`, `sheet.delete_row`, `sheet.add_section` and `sheet.delete_section`, each one undo step and all or nothing, with
//! their rules in [`crate::draw::sheet_rows`] and the registry's locked-layer rule for a
//! shape of a page (`cmd/shape/locked.rs`: a `sheet.*` call names a shape by its `id`). The sheet is named as every `sheet.*` command names it
//! and a row of a numbered section as a reference spells it (a Geometry row's `IX`, any other's one more).

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::stencils::masters::changing;
use super::{CommandSpec, has_document, optional_text, required_text};
use crate::Session;
use crate::draw::Problem;
use crate::draw::sheet_rows::{self as rows, AddRow, At, RowDone, RowRef, SectionDone};
use crate::error::{Result, bad};
use crate::sheetview::{Target, row_key_json};

#[expect(clippy::too_many_lines, reason = "command table")]
pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "sheet.add_row",
            "Insert a ShapeSheet row",
            ["Developer", "Shape Design"],
            None,
            "id: whole number, the shape whose sheet gets the row (with page: on that page, else on the first page that holds it, and with master: the shape of that master). Give one sheet: id (with \
             page), page, master (with id), style or document. Adds one row to a section the sheet has, as one undo step. The sections that take rows are Geometry, Connection Points, Controls, \
             Scratch, Shape Data, User-defined Cells, Hyperlinks, Actions, Action Tag and the stops of the two gradients. The text makes the rows of Character, Paragraph, Tabs and Text Fields, \
             layer.add those of Layers, and the comments those of Reviewer and Annotation. Answers {sheet, section, label, row, type, cells, renumbered, note}. Its section is the spelling a reference \
             uses, row the row's number (a Geometry row's IX, any other indexed row's IX plus one) or its name, and label how a reference spells it (Prop.Row_2, 3). Its cells are the cells the added \
             row holds as sheet.read gives them. Every cell the catalogue lists for the section is at its default, a Geometry row's X and Y are those of the row before it, and its other cells that \
             its type uses are at 0. Its renumbered {rows, sections, formulas, connects, work} is what an insert in the middle numbered again. An indexed row keeps its number as its key. A number \
             nobody holds is taken and nothing moves, and a number a row holds is taken by that row and the run of rows after it, which move one up. The connection points of a shape of a page are numbered with no gap: the new point takes the place asked for, and at the end the first number free. Every formula of the page that names one of them \
             is written again with its changed number, as are the Connect rows of a connection point that moved. The evaluator's own reading of a reference finds them, the bytes of the number are all \
             that change, and a text that holds the name of the section in a string is not a reference. A master's own rows and a style's own rows are numbered by the instances and the shapes that \
             read them, so an insert in the middle of those is refused and the row goes at the end. The connection points of a master's shape are the one exception: they go where asked, and the instances follow. An instance (or a shape that reads a style) that inherits the section takes its own copy of the \
             rows first, and the insert then goes in, in the same undo step. A later edit of the master's rows does not reach it. A Geometry section that holds an Ellipse or an Infinite Line row \
             holds that row alone, and such a row is added only to an empty section. An unnamed row of a named section is Row_1, Row_2 and on, the first not taken in any letter case. A refusal is in \
             words and changes nothing; page: whole number, the page, whose sheet is read when it is alone; master: whole number, the master, whose page sheet is changed when it is alone. With id it \
             is the master's shape; style: whole number, the style, whose sheet is changed; document: true. The document's sheet is changed; section: text, the section as sheet.read names it \
             (Geometry1, Scratch, User, Prop, Connections, Controls, Hyperlink, Actions, SmartTags, FillGradientStops, LineGradientStops). It may also be named by its label (Shape Data, Connection \
             Points), in any letter case; after: whole number or text, optional. The row the added one goes after (a row's name in any letter case, or its number as a reference spells it, the end \
             when it is left out); before: whole number or text, optional. The row the added one goes before (not with after); name: text, optional. The name of a row of a named section (letters, \
             digits and underscores, not starting with a digit, at most 256 characters, not a row of the section in any letter case); type: text, optional. A Geometry row's type (MoveTo, RelMoveTo, \
             LineTo, RelLineTo, ArcTo, EllipticalArcTo, RelEllipticalArcTo, PolylineTo, NURBSTo, SplineStart, SplineKnot, RelCubBezTo, RelQuadBezTo, Ellipse, InfiniteLine, LineTo when it is left out)",
            has_document,
            add_row
        ),
        cmd!(
            "sheet.delete_row",
            "Delete a ShapeSheet row",
            ["Developer", "Shape Design"],
            None,
            "id: whole number, the shape whose sheet loses the row (with page: on that page, else on the first page that holds it, and with master: the shape \
             of that master). Give one sheet: id (with page), page, master (with id), style or document. Deletes one row of a section the sheet has, as one \
             undo step. A row the sheet holds and no master or style gives is taken out. Where the section is the sheet's own the rows after it move one down, \
             and every formula of the page that names one of them is written again with its changed number. A formula that named the row itself reads #REF! \
             (REF()), as the Connect rows of a connection point are (the one glued to a point that went is dropped). A row a master or a style gives is \
             dropped by a deleted row (Del) of the sheet's, with its key and no cell, and the numbers of the other rows stay. A master's own rows keep their \
             numbers too. The connection points of a shape, of a page or of a master, are the one exception: they stay numbered with no gap, so the points after the deleted one move up, as rows of the shape's own where a master or a style gave them, and the deleted rows are the last. The shapes that take their points from a master follow it, with their formulas and lines. A line glued to a point that goes stays on the whole shape, and the deletion of a master's point that a formula of such a shape names is refused. A named row of Connection Points, Controls or Actions of a master or a style is read by its place, so only the last one is deleted there. The first row of a Geometry section cannot go while the rows after it do not begin a path. Answers {sheet, section, label, row, how, \
             renumbered}: how is removed or marked, and renumbered as sheet.add_row gives it. A refusal is in words and changes nothing; page: whole number, \
             the page, whose sheet is changed when it is alone; master: whole number, the master, whose page sheet is changed when it is alone. With id it is \
             the master's shape; style: whole number, the style, whose sheet is changed; document: true. The document's sheet is changed; section: text, the \
             section as sheet.read names it (Geometry1, Scratch, User, Prop, Connections, Controls, Hyperlink, Actions, SmartTags) or by its label (Shape \
             Data) in any letter case; row: whole number or text. The row (a row's name in any letter case, or its number as a reference spells it)",
            has_document,
            delete_row
        ),
        cmd!(
            "sheet.add_section",
            "Insert a ShapeSheet section",
            ["Developer", "Shape Design"],
            None,
            "id: whole number, the shape whose sheet gets the section (with page: on that page, else on the first page that holds it, and with master: the shape \
             of that master). Give one sheet: id (with page), page, master (with id), style or document. Adds a section as one undo step, one of those \
             sheet.sections lists in can_add. Geometry (also as Ellipse or InfiniteLine), Connection Points and Controls go on a shape only, Scratch, Shape Data, \
             User-defined Cells, Hyperlinks, Actions and Action Tag on any sheet, and Text Transform and Layer Membership on a shape. A section other than \
             Geometry is there once. An added section holds one row: a Geometry section a MoveTo and a LineTo, and an Ellipse or an Infinite Line section one row. \
             Text Transform holds the seven formulas a shape reads when it has none, and Layer Membership an empty LayerMember. Answers {sheet, section, label, \
             ix, rows, cells, renumbered}: section the spelling a reference uses (Geometry2) and rows the keys of the rows it holds. A refusal is in words and \
             changes nothing; page: whole number, the page, whose sheet is changed when it is alone; master: whole number, the master, whose page sheet is changed \
             when it is alone. With id it is the master's shape; style: whole number, the style, whose sheet is changed; document: true. The document's sheet is \
             changed; section: text. The section as sheet.sections names it in can_add (Geometry, Scratch, User, Prop, Connections, Controls, Hyperlink, Actions, \
             SmartTags, Text Transform, Layer Membership) or by its label, in any letter case; variant: text, optional, only for Geometry: Ellipse or InfiniteLine",
            has_document,
            add_section
        ),
        cmd!(
            "sheet.delete_section",
            "Delete a ShapeSheet section",
            ["Developer", "Shape Design"],
            None,
            "id: whole number, the shape whose sheet loses the section (with page: on that page, else on the first page that holds it, and with master: the shape of that master). \
             Give one sheet: id (with page), page, master (with id), style or document. \
             Deletes a section as one undo step, the ones sheet.sections lists in can_delete (Shape Transform never). A section the sheet holds and no master or style gives is taken out with its rows, and a formula of the page that names its rows reads #REF! \
             (REF()), and a Geometry section that goes numbers the later ones again and the formulas that name them follow. A section a master or a style gives is dropped by a deleted section (Del) of the sheet's. Text Transform and Layer Membership \
             are deleted by taking their cells out, and a shape then reads the defaults of the block again. Answers {sheet, section, label, ix, how, removed_cells, renumbered}. A refusal is in words and changes nothing; \
             page: whole number, the page, whose sheet is changed when it is alone; \
             master: whole number, the master, whose page sheet is changed when it is alone. With id it is the master's shape; \
             style: whole number, the style, whose sheet is changed; \
             document: true. The document's sheet is changed; \
             section: text, the section as sheet.read names it (Geometry1, Scratch, User, Prop, Connections, Controls, Hyperlink, Actions, SmartTags, Text Transform, Layer Membership) or by its label, in any letter case",
            has_document,
            delete_section
        ),
    ]
}

/// A row a call gives for `key`: a whole number from 0 to 4,294,967,295 or text.
fn row_ref(p: &Value, key: &str, cmd: &str) -> Result<Option<RowRef>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(RowRef::Text(text.clone()))),
        Some(value) => match value.as_u64().and_then(|n| u32::try_from(n).ok()) {
            Some(n) => Ok(Some(RowRef::Number(n))),
            None => Err(bad(cmd, format!("`{key}` must be a row's name or a whole number from 0 to {}", u32::MAX))),
        },
    }
}

/// The renumbering an answer reports.
fn renumbered_json(r: &rows::Renumbered) -> Value {
    json!({
        "rows": r.rows,
        "sections": r.sections,
        "formulas": r.formulas,
        "connects": r.connects,
        "copied": {"rows": r.copied_rows, "cells": r.copied_cells},
        "work": {"visited": r.work.visited, "parsed": r.work.parsed, "located": r.work.located},
    })
}

fn row_json(done: &RowDone) -> Value {
    let (row, label) = done.section.key.as_ref().map_or((Value::Null, String::new()), |key| row_key_json(key, &done.row));
    let mut out = json!({
        "sheet": done.place.json(),
        "section": done.section.name,
        "label": label,
        "row": row,
        "type": done.row_type,
        "renumbered": renumbered_json(&done.renumbered),
    });
    if let Some(map) = out.as_object_mut() {
        if let Some(how) = done.how {
            map.insert("how".into(), json!(how.word()));
        } else {
            map.insert("cells".into(), Value::Array(done.cells.iter().map(|c| c.json()).collect()));
        }
        if let Some(note) = &done.note {
            map.insert("note".into(), json!(note));
        }
    }
    out
}

fn section_json(done: &SectionDone) -> Value {
    let rows: Vec<Value> = done.section.key.as_ref().map_or_else(Vec::new, |key| done.rows.iter().map(|row| row_key_json(key, row).0).collect());
    let mut out = json!({
        "sheet": done.place.json(),
        "section": done.section.name,
        "label": done.section.label,
        "ix": done.section.ix,
        "rows": rows,
        "renumbered": renumbered_json(&done.renumbered),
    });
    if let Some(map) = out.as_object_mut() {
        match done.how {
            Some(how) => {
                map.insert("how".into(), json!(how.word()));
                map.insert("removed_cells".into(), json!(done.removed_cells));
            }
            None => {
                map.insert("cells".into(), Value::Array(done.cells.iter().map(|c| c.json()).collect()));
            }
        }
    }
    out
}

/// Makes `change` in the sheet `target` names. A master whose sheet it is, or the sheet of a shape of it, gets a new `UniqueID` with it.
fn made<T>(
    doc: &mut Document,
    target: &Target,
    cmd: &str,
    change: impl FnOnce(&mut Document) -> std::result::Result<T, Problem>,
) -> Result<(T, bool)> {
    let masters: Vec<u32> = target.master().into_iter().collect();
    changing(doc, &masters, cmd, |doc| change(doc).map(|done| (done, true)).map_err(|problem| problem.into_engine(cmd)))
}

/// `sheet.add_row`.
fn add_row(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "sheet.add_row";
    let target = Target::from_params(p).map_err(|words| bad(ID, words))?;
    let section = required_text(p, "section", ID)?;
    let (after, before) = (row_ref(p, "after", ID)?, row_ref(p, "before", ID)?);
    let at = match (after, before) {
        (Some(_), Some(_)) => return Err(bad(ID, "give after or before, not both")),
        (Some(row), None) => At::After(row),
        (None, Some(row)) => At::Before(row),
        (None, None) => At::End,
    };
    let request = AddRow {
        section: section.to_owned(),
        at,
        name: optional_text(p, "name", ID)?.map(str::to_owned),
        row_type: optional_text(p, "type", ID)?.map(str::to_owned),
    };
    let done = s.edit_if("Insert row", |doc| made(doc, &target, ID, |doc| rows::add_row(doc, &target, &request)))?;
    Ok(row_json(&done))
}

/// `sheet.delete_row`.
fn delete_row(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "sheet.delete_row";
    let target = Target::from_params(p).map_err(|words| bad(ID, words))?;
    let section = required_text(p, "section", ID)?;
    let row = row_ref(p, "row", ID)?.ok_or_else(|| bad(ID, "missing `row`"))?;
    let done = s.edit_if("Delete row", |doc| made(doc, &target, ID, |doc| rows::delete_row(doc, &target, section, &row)))?;
    Ok(row_json(&done))
}

/// `sheet.add_section`.
fn add_section(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "sheet.add_section";
    let target = Target::from_params(p).map_err(|words| bad(ID, words))?;
    let section = required_text(p, "section", ID)?;
    let variant = optional_text(p, "variant", ID)?;
    let done = s.edit_if("Insert section", |doc| made(doc, &target, ID, |doc| rows::add_section(doc, &target, section, variant)))?;
    Ok(section_json(&done))
}

/// `sheet.delete_section`.
fn delete_section(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "sheet.delete_section";
    let target = Target::from_params(p).map_err(|words| bad(ID, words))?;
    let section = required_text(p, "section", ID)?;
    let done = s.edit_if("Delete section", |doc| made(doc, &target, ID, |doc| rows::delete_section(doc, &target, section)))?;
    Ok(section_json(&done))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/cmd/sheet_rows/tests.rs"]
mod tests;
