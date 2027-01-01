//! Custom shapes: a `draw:custom-shape`'s
//! `draw:enhanced-geometry` read into `Geometry` sections, `User` rows for its modifiers and equations, `Control` rows for its handles, `Connection`
//! rows for its glue points, and the text block's cells.
//!
//! Every quantity is a [`Q`]: its value, worked out, and the ShapeSheet expression for it when it is not a plain number (a coordinate that names a
//! modifier or an equation reads the `User` row, R11: `Width*User.ODFEq0/21600`). An arc's points are worked out with `ATAN2`, `SIN` and `COS` by
//! arithmetic on [`Q`]s when any parameter is a formula. **Cost**: every row and cell is charged to the item cap as it is made (a formula cell by the
//! nodes of its parse, `cells::Forms`), every command group to the page's path budget, and a path that makes more subpaths or rows than a section
//! holds is `xml_too_complex`. Past [`MOST_FORMULA`] characters, or nested past the formula crate's limit, an expression is let go of and the cell
//! holds the value alone, and equations are bounded and evaluated once each ([`super::equations`]).

mod box_of_frame;
mod builder;
mod ctx;
mod equation_rows;
mod faces;
mod frame;
mod handles;
mod path_fault;
pub(crate) mod path_sections;
pub(crate) mod preset;
mod preset_sections;
mod q;
mod space;
mod subpath;
mod text_block;
mod the_box;
mod view_rows;

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Cell, CellName, Row, Section};

use super::equations::{self, ByName};
use super::geometry::Budget;
use super::shapes::{Units, row};
use crate::error::OdgError;
use crate::read::values::cells;
use crate::read::values::names::{Attrs, Names, Ns};
use crate::read::values::units;
use crate::read::{Reader, cost};
pub(crate) use box_of_frame::{box_of_path, box_of_shape, has_box_of_the_frame, sides_of_the_frame};
use ctx::Ctx;
use equation_rows::Equations;
use handles::{Driven, handles};
use path_fault::PathFault;
pub(crate) use preset::is_a_preset;
use preset_sections::preset_sections;
use q::Q;
use space::Space;
use subpath::Subpath;
pub(crate) use text_block::TextArea;
use text_block::text_block;
use view_rows::view_rows;

/// The longest expression a [`Q`] keeps; past it the quantity is its value alone.
const MOST_FORMULA: usize = 500;

/// Which axis a coordinate is on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Axis {
    X,
    Y,
}

/// A token of a path: a command or a parameter.
enum Tok<'p> {
    Cmd(char),
    Param(&'p str),
}

/// Reads the whole of a custom shape's geometry.
pub(crate) struct Custom {
    /// The `Geometry` sections (IX from 0), or none when the shape is drawn as its box by the caller.
    pub sections: Vec<Arc<Section>>,
    /// The `User` section: `ODFMod<n>` and `ODFEq<i>` rows.
    pub user: Option<Section>,
    /// The `Control` section: a row for each editable handle.
    pub controls: Option<Section>,
    /// Rows `IX` 4 on of the `Connection` section: a custom shape's listed glue points.
    pub glue: Vec<Arc<Row>>,
    /// Whether the standard rows 0 to 3 are made.
    pub standard_glue: bool,
    /// The text block's cells, but its turn.
    pub text_block: Vec<(&'static str, Cell)>,
    /// The first rectangle of `draw:text-areas`, whose cells those are.
    pub area: Option<TextArea>,
    /// `draw:text-rotate-angle`, degrees, as the file says it (0 when it says none or a turn that is no number): the caller makes `TxtAngle` of it beside the shape's
    /// flips (`read::shapes::text_turn`).
    pub text_turn: f64,
    pub mirror_x: bool,
    pub mirror_y: bool,
    /// The geometry draws as the frame's box: the caller gives it the rectangle.
    pub as_box: bool,
    /// The type `ellipse` with no path of either name: the caller gives it the `Ellipse` row of a `draw:ellipse` of its frame.
    pub ellipse: bool,
    /// What the shape is, when it is an object DiaCraft cannot draw: `fontwork`.
    pub object: Option<&'static str>,
}

/// The `draw:enhanced-geometry` of a custom shape and what reading it takes. The path is made into rows where it is the shape's own, and not where the geometry is its master's.
pub(crate) struct Geometry<'a, 't> {
    pub(crate) names: &'a mut Names<'t>,
    pub(crate) eg: &'t El,
    pub(crate) space_of: (f64, f64, Units),
    pub(crate) budget: &'a mut Budget,
    pub(crate) has: (bool, bool),
    pub(crate) own_path: bool,
}
/// A path's row being made: its type and cells.
type RowOut = (&'static str, Vec<(&'static str, Cell)>);

/// The subpaths of a geometry.
type Parts = Vec<Subpath>;

impl Default for Custom {
    fn default() -> Custom {
        Custom {
            sections: Vec::new(),
            user: None,
            controls: None,
            glue: Vec::new(),
            standard_glue: true,
            text_block: Vec::new(),
            area: None,
            text_turn: 0.0,
            mirror_x: false,
            mirror_y: false,
            as_box: true,
            object: None,
            ellipse: false,
        }
    }
}

/// A token that is one number written plainly, as a path writes them.
fn plain_number(token: &str) -> Option<f64> {
    let first = token.bytes().next()?;
    if !(first.is_ascii_digit() || first == b'-' || first == b'+' || first == b'.') {
        return None;
    }
    token.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// Whether an expression's text is one term, which needs no brackets round it.
fn single_term(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'!'))
}

fn paren(text: &str) -> String {
    if single_term(text) || whole_bracket(text) { text.to_owned() } else { format!("({text})") }
}

/// Whether the text is one bracket from end to end: its first `(` is closed by its last character.
fn whole_bracket(text: &str) -> bool {
    if !(text.starts_with('(') && text.ends_with(')')) {
        return false;
    }
    let mut depth = 0usize;
    for (at, b) in text.bytes().enumerate() {
        match b {
            b'(' => depth += 1,
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return at + 1 == text.len();
                }
            }
            _ => {}
        }
    }
    false
}

/// A formula cell for `text`, or a cell that holds `value` alone when the text would nest deeper than the formula crate reads (the quantities
/// are composed into larger expressions, which add brackets to the ones they hold: a parameter that nests to the limit does not fit in its
/// cell), so that no cell holds a formula that does not parse for its nesting.
fn formula_cell(forms: &mut cells::Forms, text: &str, value: f64, unit: Option<&str>) -> Cell {
    if equations::nesting(text) > equations::MOST_NESTING { cells::length(value, unit) } else { forms.cell(text, value, unit) }
}

/// An error cell: the value 0 and the error's name.
fn error_cell(code: &'static str, unit: Option<&str>) -> Cell {
    let mut cell = cells::length(0.0, unit);
    cell.error = Some(Arc::from(code));
    cell
}

/// The commands, and how many parameters one group of each takes.
fn arity(command: char) -> Option<usize> {
    Some(match command {
        'M' | 'L' | 'X' | 'Y' => 2,
        'Q' | 'G' => 4,
        'C' | 'T' | 'U' => 6,
        'A' | 'B' | 'V' | 'W' => 8,
        'Z' | 'N' | 'F' | 'S' | 'H' | 'I' | 'J' | 'K' => 0,
        _ => return None,
    })
}

/// A path's tokens: parameters are separated by white space or commas, and a command letter may stand against the parameter after it and the number before it.
fn tokens(path: &str) -> Vec<Tok<'_>> {
    let mut out = Vec::new();
    for word in path.split(|c: char| c.is_ascii_whitespace() || c == ',').filter(|w| !w.is_empty()) {
        let mut rest = word;
        while let Some(first) = rest.chars().next() {
            let is_command = first.is_ascii_uppercase();
            let (token, after) = rest.split_at_checked(if is_command { 1 } else { equations::parameter_length(rest) }).unwrap_or((rest, ""));
            out.push(if is_command { Tok::Cmd(first) } else { Tok::Param(token) });
            rest = after;
        }
    }
    out
}

/// The mirrors a custom shape's `draw:enhanced-geometry` (its attributes `attrs`) gives the model as `FlipX` and `FlipY`, an object the reader does not
/// draw (a fontwork) among them (the bullet on flips, item 1). What [`read`] and the shape's caller do, for the first pass of a page to ask first.
pub(crate) fn mirrors(attrs: &Attrs<'_>) -> (bool, bool) {
    let flag = |local: &str| attrs.peek(Ns::Draw, local).and_then(units::boolean).unwrap_or(false);
    (flag("mirror-horizontal"), flag("mirror-vertical"))
}

/// Whether the geometry whose attributes `draw:text-path`, `svg:viewBox` and `draw:type` have these values makes [`read`] stop **before it reads a glue point**: an object the reader does not
/// draw (a fontwork) returns at once, and so does a view box with no width or height (the shape is drawn as its frame). An extrusion is read whole. A custom shape that lists glue points and
/// is one of these has the four standard rows and none of the listed ones, so what its geometry lists says nothing of the rows it has: the writer asks this to count the points of the
/// geometry element a file held that are rows of the model. Each value is as the file spells it, `None` for no such attribute.
pub(crate) fn reads_no_glue_points(text_path: Option<&str>, view_box: Option<&str>, ty: Option<&str>) -> bool {
    let on = |value: Option<&str>| value.and_then(units::boolean).unwrap_or(false);
    let has_none = |text| matches!(super::geometry::view_box(text), Some(Err(_))) && !has_box_of_the_frame(text, ty);
    on(text_path) || view_box.is_some_and(has_none)
}

/// How the geometry's type reads: a preset (`ooxml-*`), or another name.
pub(crate) fn preset_name(ty: &str) -> Option<&str> {
    ty.strip_prefix("ooxml-").filter(|n| !n.is_empty())
}

/// Reads `eg`, the `draw:enhanced-geometry` of a custom shape of `w` by `h` inches. `has_fill` and `has_stroke` are what
/// `hasfill` and `hasstroke` read. The element's own namespace declarations are in force: the caller entered it.
pub(crate) fn read<'t>(r: &mut Reader, Geometry { names, eg, space_of, budget, has, own_path }: Geometry<'_, 't>) -> Result<Custom, OdgError> {
    let mut attrs = names.attrs(eg);
    r.saw_attrs(attrs.len());
    let mut out = Custom::default();
    let Some(frame::Frame { ty, vb, space, log, place_vb, place_space, place_log }) = frame::custom_frame(r, &mut attrs, space_of, &mut out) else {
        return Ok(out);
    };
    let two_boxes = vb != place_vb || log != place_log;
    let mods = modifiers(r, attrs.peek(Ns::Draw, "modifiers"))?;
    let equations_in = frame::child_equations(names, eg)?;
    let mut ctx = Ctx {
        by_name: ByName::new(),
        vb,
        stretch: space.stretch,
        log,
        has_fill: has.0,
        has_stroke: has.1,
        mods,
        values: Vec::new(),
        work: equations::Work::default(),
        named_mods: BTreeSet::new(),
        unpaid: 0,
        track_uses: false,
        uses: BTreeSet::new(),
    };
    let place_box = two_boxes.then_some((place_vb, place_log));
    let equations = Equations::before_the_path(r, names, &equations_in, &mut ctx, place_box)?;
    out.as_box = false;
    let paths = [attrs.peek(Ns::Drawooo, "enhanced-path"), attrs.peek(Ns::Draw, "enhanced-path")];
    let face_row = frame::custom_path(r, &mut ctx, budget, (space, own_path), paths, ty, &mut out)?;
    let mut user_rows = equations.after_the_path(r, &mut ctx)?;
    user_rows.extend(face_row);
    text_block(r, &mut ctx, place_space, attrs.peek(Ns::Draw, "text-areas"), attrs.peek(Ns::Draw, "text-rotate-angle"), &mut out)?;
    out.standard_glue =
        !(attrs.peek(Ns::Draw, "glue-point-type") == Some("none") && attrs.peek(Ns::Draw, "glue-points").is_none_or(|g| g.trim().is_empty()));
    out.glue = listed_glue(r, &mut ctx, place_space, attrs.peek(Ns::Draw, "glue-points"), attrs.peek(Ns::Draw, "glue-point-leaving-directions"))?;
    let handles = handles(r, names, eg, &mut ctx, place_space)?;
    out.controls = handles.0;
    // A shape no formula of which can name a side of its box has no row of it.
    let has_formulas =
        !(user_rows.is_empty() && out.sections.is_empty() && out.glue.is_empty() && out.text_block.is_empty() && out.controls.is_none());
    if has_formulas {
        user_rows.splice(0..0, view_rows(r, space)?);
    }
    out.user = user_section(r, &mut ctx, user_rows, handles.1)?;
    r.report.work.equations = r.report.work.equations.saturating_add(ctx.work.equations);
    r.report.work.equation_ops = r.report.work.equation_ops.saturating_add(ctx.work.ops);
    r.report.work.equation_steps = r.report.work.equation_steps.saturating_add(ctx.work.steps);
    r.report.work.expression_bytes = r.report.work.expression_bytes.saturating_add(ctx.work.compiled);
    Ok(out)
}

/// The values of `draw:modifiers`: numbers separated by white space; one that is not a number reads as 0, with a warning.
fn modifiers(r: &mut Reader, text: Option<&str>) -> Result<Vec<f64>, OdgError> {
    let Some(text) = text else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for item in text.split_ascii_whitespace() {
        if out.len() >= diacraft_doc::MAX_ROWS_PER_SECTION {
            return Err(OdgError::TooComplex { what: "modifiers in one shape", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
        }
        out.push(units::number_any(item).unwrap_or_else(|| {
            r.warn("modifier_unreadable", || "an adjustment value of a shape is not a number; it reads as 0".to_owned());
            0.0
        }));
    }
    r.path_units(out.len());
    Ok(out)
}

/// A row keyed by its name.
fn named_row(name: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    for (n, cell) in cells {
        row.cells.insert(CellName::new(n), cell);
    }
    Arc::new(row)
}

/// The `Geometry` sections of what the builder made, charged already.
fn sections_of(r: &mut Reader, parts: Parts) -> Result<Vec<Arc<Section>>, OdgError> {
    let mut out = Vec::with_capacity(parts.len());
    for (n, Subpath { rows, no_fill, no_line, is_covered, .. }) in parts.into_iter().enumerate() {
        let mut section = Section::new("Geometry", Some(u32::try_from(n).unwrap_or(u32::MAX)));
        let is_hidden = no_fill && no_line;
        for (name, on) in [("NoShow", is_hidden), ("NoFill", !is_hidden && (no_fill || is_covered)), ("NoLine", !is_hidden && no_line)] {
            if on {
                r.take_items(cost::SECTION_CELLS)?;
                r.take_cells(1)?;
                section.cells.insert(CellName::new(name), cells::plain(1.0));
            }
        }
        for (i, (ty, cells)) in rows.into_iter().enumerate() {
            section.rows.push(row(u32::try_from(i + 1).unwrap_or(u32::MAX), Some(ty), cells));
        }
        out.push(Arc::new(section));
    }
    Ok(out)
}

/// A custom shape's listed glue points, `draw:glue-points`: rows `IX` 4 on, `X` and `Y` by the mapping, the direction from the way out in
/// `draw:glue-point-leaving-directions`, if any.
fn listed_glue(r: &mut Reader, ctx: &mut Ctx<'_>, space: Space, points: Option<&str>, directions: Option<&str>) -> Result<Vec<Arc<Row>>, OdgError> {
    let Some(points) = points else { return Ok(Vec::new()) };
    // Counted before they are collected: a list longer than a section holds rows is refused first.
    if points.split_ascii_whitespace().count() / 2 > diacraft_doc::MAX_ROWS_PER_SECTION.saturating_sub(4) {
        return Err(OdgError::TooComplex { what: "glue points in one shape", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
    }
    let tokens: Vec<&str> = points.split_ascii_whitespace().collect();
    let angles: Vec<f64> = directions
        .map(|d| {
            d.split(|c: char| c == ';' || c == ',' || c.is_ascii_whitespace())
                .filter(|s| !s.is_empty())
                .map(|s| units::angle_degrees(s).unwrap_or(f64::NAN))
                .collect()
        })
        .unwrap_or_default();
    let mut rows = Vec::new();
    for (j, pair) in tokens.as_chunks::<2>().0.iter().enumerate() {
        let [px, py] = *pair;
        let mut side = |axis, token: &str| space.far_literal(Some(axis), token).unwrap_or_else(|| ctx.param(token));
        let (x, y) = (side(Axis::X, px), side(Axis::Y, py));
        ctx.charge(r)?;
        let ix = u32::try_from(j + 4).unwrap_or(u32::MAX);
        let mut cells_out: Vec<(&'static str, Cell)> = vec![("X", glue_cell(r, space, Axis::X, &x)), ("Y", glue_cell(r, space, Axis::Y, &y))];
        if let Some(a) = angles.get(j).copied().filter(|a| a.is_finite()) {
            let way = (round15(a.to_radians().cos()), round15(-a.to_radians().sin()));
            let at = (space.share(Axis::X, x.v) * space.w, space.share(Axis::Y, y.v) * space.h);
            let (dx, dy) = crate::ext::connects::glue_way::cells_for(at, (space.w, space.h), way);
            cells_out.extend([("DirX", cells::plain(dx)), ("DirY", cells::plain(dy))]);
        }
        r.take_items(cost::ROW)?;
        r.take_cells(cells_out.len())?;
        rows.push(row(ix, None, cells_out));
    }
    Ok(rows)
}

/// An angle in degrees as radians' cosine or sine rounded to 15 places, as R16 says; `a` is read in degrees here.
fn round15(n: f64) -> f64 {
    let r = (n * 1.0e15).round() / 1.0e15;
    if r.is_finite() { r } else { 0.0 }
}

/// The cell of a glue point's coordinate: `Width*k` or the formula of R11.
fn glue_cell(r: &mut Reader, space: Space, axis: Axis, q: &Q) -> Cell {
    let (size, unit) = (space.size(axis), space.unit(axis));
    if let Some(code) = q.err {
        return error_cell(code, unit);
    }
    let q = &*space.follows(axis, q);
    let share = space.share(axis, q.v);
    match &q.e {
        None => cells::share(&mut r.forms, Space::word(axis), share, size, unit),
        Some(e) => {
            let word = Space::word(axis);
            let part = space.share_text(axis, e);
            let text = if axis == Axis::X { format!("{word}*{part}") } else { format!("{word}*({part})") };
            formula_cell(&mut r.forms, &text, share * size, unit)
        }
    }
}

/// The `User` section: `ODFMod<n>` for each modifier, as the number or, when a handle drives it, the formula of R13, and a row of 0 for
/// each modifier past the list that a formula names, then `more`, the rows of the equations and of the faces.
fn user_section(r: &mut Reader, ctx: &mut Ctx<'_>, more: Vec<Arc<Row>>, driven: Driven) -> Result<Option<Section>, OdgError> {
    let past: Vec<u32> = ctx.named_mods.iter().copied().filter(|n| *n as usize >= ctx.mods.len()).collect();
    let rows = ctx.mods.len() + past.len() + more.len();
    if rows == 0 {
        return Ok(None);
    }
    if rows > diacraft_doc::MAX_ROWS_PER_SECTION {
        return Err(OdgError::TooComplex { what: "modifiers and equations in one shape", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
    }
    r.take_items(cost::SECTION)?;
    let mut section = Section::new(crate::sections::USER, None);
    for (n, v) in ctx.mods.clone().into_iter().enumerate() {
        let n = u32::try_from(n).unwrap_or(u32::MAX);
        let cell = match driven.get(&n) {
            Some(formula) => r.forms.cell(formula, v, None),
            None => cells::plain(v),
        };
        r.take_items(cost::ROW)?;
        r.take_cells(1)?;
        section.rows.push(named_row(&format!("ODFMod{n}"), vec![("Value", cell)]));
    }
    for n in past {
        r.warn("modifier_missing", || "a formula of a shape asks for an adjustment value that the shape does not have; it reads as 0".to_owned());
        r.take_items(cost::ROW)?;
        r.take_cells(1)?;
        let cell = match driven.get(&n) {
            Some(formula) => r.forms.cell(formula, 0.0, None),
            None => cells::plain(0.0),
        };
        section.rows.push(named_row(&format!("ODFMod{n}"), vec![("Value", cell)]));
    }
    section.rows.extend(more);
    Ok(Some(section))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/elements/custom/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/odg/src/read/elements/custom/kani_proofs.rs"]
mod kani_proofs;
