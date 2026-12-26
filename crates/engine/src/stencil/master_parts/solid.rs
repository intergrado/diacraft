//! **The bodies of the solid masters**: [`fill`] fills the figure of a built-in master that looks solid, so that it hides what lies behind it, takes a theme's fill and is met by a click inside it
//! (`docs/commands/shapes.md`). It runs after the master's family and after `art`, and changes nothing but fills: no line, size, point, menu, handle or word.
//!
//! The table `solid/bodies.tsv` names each master, the part that draws its figure (`-` for the shape itself, else a member's name), its **body**, the outermost closed runs of that figure, and `white` where
//! a theme leaves the fill white, as its spec has it (M13): the lines of a shape along a line have the colour that a theme gives such a shape's fill, and its marks would not be seen on it. The
//! words of a body, one after the other, count the `Geometry` sections and their runs from 0:
//!
//! * `2` is the whole section 2, whose own `NoFill` becomes 0.
//! * `2.1` is the run 1 of section 2, which shares the section with lines or with figures inside the body.
//! * `2.1~5` is that run while the section 5, which holds the body otherwise, is not shown.
//! * `M x,y x,y …` is an outline of its own in shares of the box, for outlines that cross: a shape is filled where an odd number of its outlines lie, so two that cross leave a hole.
//!   It goes round them both, or **over the place that both cover**, where it is the third and fills it.
//!
//! What is no whole section goes into sections that are filled and draw no line, after the others: the fill of a shape is painted before its lines, whatever the order. **Each run has one of its
//! own**, closed where the figure leaves it open, and so have the runs of a whole section of more than one: a fill joins the runs of one section by straight edges, and three starts already
//! enclose an area. Every other section of the figure is lines alone. A group that draws its body itself draws it behind its members, so that it covers no words. **A figure whose fill is the ink of its solid marks** (a diode's triangle) keeps it, and its body goes on a member behind all others.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Cells, Links, Row, Section, Shape, ShapeList, ShapeType, Sheet, Value};

use crate::formatting::is_filled_as_a_line;
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, flagged_section, plain, put, row};

/// The table: a line for each figure, its columns parted by tabs, in the order of the masters' ids.
const BODIES: &str = include_str!("solid/bodies.tsv");

/// The part column of a figure that the master's own shape draws.
const ITSELF: &str = "-";

/// The name of the member that holds the body of a figure whose own fill is an ink.
const BODY: &str = "Body";

/// How near the two ends of a run come where it is closed, in inches or in shares of the box.
const SAME: f64 = 1.0e-9;

/// A line of the table.
#[derive(Clone, Copy, Debug)]
struct Figure {
    master: &'static str,
    part: &'static str,
    body: &'static str,
    /// Whether its fill is white under a theme too.
    white: bool,
}

/// A piece of a body.
#[derive(Clone, Debug, PartialEq)]
enum Piece {
    /// The section of this index, whole.
    Section(u32),
    /// One run of a section, or all of them, shown while the section `unless` is not.
    Runs { section: u32, run: Option<usize>, unless: Option<u32> },
    /// An outline in shares of the box.
    Outline(Vec<(f64, f64)>),
}

/// Fills the figures that the table names for `spec` on its built `shape`. Whether it has any.
pub(in crate::stencil) fn fill(spec: &MasterSpec, shape: &mut Shape) -> bool {
    let mut any = false;
    for figure in figures().filter(|figure| figure.master == spec.id) {
        any = true;
        let pieces = pieces_of(figure.body);
        let Some(host) = part_of(shape, figure.part) else {
            log::warn!("the master {} has no part {} for its body", spec.id, figure.part);
            continue;
        };
        if has_marks(host) {
            let member = behind(&pieces, figure.white, host);
            put_behind(shape, member);
        } else {
            filled(&pieces, figure.white, host);
        }
    }
    any
}

/// Whether a drop of `spec` along a line is filled: the table names it.
pub(in crate::stencil) fn drops_filled(spec: &MasterSpec) -> bool {
    spec.is_connector() && figures().any(|figure| figure.master == spec.id)
}

/// The lines of the table.
fn figures() -> impl Iterator<Item = Figure> {
    BODIES.lines().filter(|line| !line.starts_with('#')).filter_map(|line| {
        let mut columns = line.split('\t');
        Some(Figure { master: columns.next()?, part: columns.next()?, body: columns.next()?, white: columns.next() == Some("white") })
    })
}

/// The pieces that the words `body` name. A word that names none is left out.
fn pieces_of(body: &str) -> Vec<Piece> {
    let (words, outlines) = body.split_once('M').unwrap_or((body, ""));
    let outlined = outlines.split('M').map(|outline| outline.split_whitespace().filter_map(place).collect::<Vec<_>>());
    words.split_whitespace().filter_map(piece).chain(outlined.filter(|places| places.len() > 2).map(Piece::Outline)).collect()
}

/// A place `x,y` of an outline.
fn place(word: &str) -> Option<(f64, f64)> {
    let (x, y) = word.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

/// The piece that a word with no outline names.
fn piece(word: &str) -> Option<Piece> {
    let (of, unless) = word.split_once('~').map_or((word, None), |(of, unless)| (of, Some(unless)));
    let (section, run) = of.split_once('.').map_or((of, None), |(section, run)| (section, Some(run)));
    let section = section.parse().ok()?;
    if run.is_none() && unless.is_none() {
        return Some(Piece::Section(section));
    }
    let (run, unless) = (run.map(str::parse).transpose().ok()?, unless.map(str::parse).transpose().ok()?);
    Some(Piece::Runs { section, run, unless })
}

/// The part of `shape` that the table calls `name`.
pub(super) fn part_of<'a>(shape: &'a mut Shape, name: &str) -> Option<&'a mut Shape> {
    if name == ITSELF {
        return Some(shape);
    }
    let at = shape.children.iter().position(|member| member.name.as_deref() == Some(name))?;
    shape.children.get_mut(at).map(Arc::make_mut)
}

pub(super) fn number(cells: &Cells, name: &str) -> Option<f64> {
    cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number)
}

/// Fills with white under every theme: a colour of its own, and no gradient, which a variant of a theme would lay over it.
pub(super) fn stay_white(cells: &mut Cells) {
    put(cells, "FillForegnd", Cell::with_formula("RGB(255,255,255)", None));
    put(cells, "FillGradientEnabled", plain(0.0));
}

fn is_geometry(section: &Section) -> bool {
    section.name.as_str() == "Geometry"
}

/// The `Geometry` section of the index `ix`.
pub(super) fn section_at(sheet: &Sheet, ix: u32) -> Option<&Section> {
    sheet.sections.iter().map(|section| &**section).find(|section| is_geometry(section) && section.ix == Some(ix))
}

/// The index of a `Geometry` section after those of `sheet`.
fn next_section(sheet: &Sheet) -> u32 {
    sheet.sections.iter().filter(|section| is_geometry(section)).filter_map(|section| section.ix).max().map_or(0, |ix| ix.saturating_add(1))
}

/// Whether `host` paints solid marks with its line's colour: its one fill is theirs.
fn has_marks(host: &Shape) -> bool {
    let sheet = &host.sheet;
    let solid = |section: &Section| is_geometry(section) && number(&section.cells, "NoFill") != Some(1.0);
    is_filled_as_a_line(host) && number(&sheet.cells, "FillPattern") != Some(0.0) && sheet.sections.iter().any(|section| solid(section))
}

/// Fills the figure of `host` with the shape's fill, or with `white`: the body alone, under all its lines and behind its members.
fn filled(pieces: &[Piece], white: bool, host: &mut Shape) {
    let ink = is_filled_as_a_line(host);
    let holds_members = !host.children.is_empty();
    let sheet = Arc::make_mut(&mut host.sheet);
    let draws_no_line = |section: &Section| is_geometry(section) && number(&section.cells, "NoLine") == Some(1.0);
    if pieces.iter().all(|piece| matches!(piece, Piece::Outline(_)))
        && sheet.sections.iter().all(|section| !is_geometry(section) || draws_no_line(section))
    {
        // The member draws its fill alone, and the outlines are the whole of it: nothing is left for the sections that they stand for.
        sheet.remove_sections(draws_no_line);
    }
    let next = next_section(sheet);
    let pieces = apart(pieces, sheet);
    let made = sections_of(&pieces, sheet, next);
    if ink {
        // Its marks are lines, and the ink would fill its body: the fill is the style's, as that of any shape.
        sheet.remove_cell(&CellAddr::direct("FillForegnd"));
    }
    if white {
        stay_white(&mut sheet.cells);
    }
    if holds_members && sheet.cell("DisplayMode").is_none() {
        put(&mut sheet.cells, "DisplayMode", plain(1.0));
    }
    if number(&sheet.cells, "FillPattern") == Some(0.0) {
        put(&mut sheet.cells, "FillPattern", plain(1.0));
    }
    for section in sheet.sections.iter_mut().filter(|section| is_geometry(section)) {
        let whole = section.ix.is_some_and(|ix| pieces.contains(&Piece::Section(ix)));
        put(&mut Arc::make_mut(section).cells, "NoFill", plain(if whole { 0.0 } else { 1.0 }));
    }
    for section in made {
        sheet.push_section(Arc::new(section));
    }
}

/// The member that holds the body of the figure of `host`: over the whole box, filled as any shape is, with no line. A theme rounds it as it rounds the outline that it lies under (`theme/masters/figure.rs`).
fn behind(pieces: &[Piece], white: bool, host: &Shape) -> Shape {
    let mut own = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for (name, text) in [("PinX", "Width*0.5"), ("PinY", "Height*0.5"), ("Width", "Width"), ("Height", "Height")] {
        put(&mut own.cells, name, Cell::with_formula(&format!("GUARD(Sheet.{MASTER_SHAPE_ID}!{text})"), None).with_unit("IN"));
    }
    for (name, text) in [("LocPinX", "Width*0.5"), ("LocPinY", "Height*0.5")] {
        put(&mut own.cells, name, Cell::with_formula(text, None).with_unit("IN"));
    }
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode", "LinePattern"] {
        put(&mut own.cells, flat, plain(0.0));
    }
    put(&mut own.cells, "FillPattern", plain(1.0));
    if white {
        stay_white(&mut own.cells);
    }
    // No section of the figure is here, so a whole one is copied too.
    let copied: Vec<Piece> = pieces
        .iter()
        .map(|piece| match piece {
            Piece::Section(section) => Piece::Runs { section: *section, run: None, unless: None },
            other => other.clone(),
        })
        .collect();
    for section in sections_of(&copied, &host.sheet, 0) {
        own.push_section(Arc::new(section));
    }
    let name: Arc<str> = Arc::from(BODY);
    Shape { name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Shape, sheet: Arc::new(own), ..Shape::new(MASTER_SHAPE_ID) }
}

/// Puts `member` behind the members of `shape`, with the id after the highest one. A shape that was one piece is one for the pointer still.
fn put_behind(shape: &mut Shape, member: Shape) {
    if shape.kind != ShapeType::Group {
        put(&mut Arc::make_mut(&mut shape.sheet).cells, "SelectMode", plain(0.0));
        shape.kind = ShapeType::Group;
    }
    let held = std::mem::take(&mut shape.children);
    let id = held.iter().map(|other| other.id).fold(MASTER_SHAPE_ID, u32::max).saturating_add(1);
    shape.children = ShapeList::from_vec(std::iter::once(Arc::new(Shape { id, ..member })).chain(held.iter().map(Arc::clone)).collect());
}

/// `pieces` with every whole section of more than one run as its runs.
fn apart(pieces: &[Piece], sheet: &Sheet) -> Vec<Piece> {
    let many = |section: u32| section_at(sheet, section).is_some_and(|source| runs(source).len() > 1);
    let one = |piece: &Piece| match piece {
        Piece::Section(section) if many(*section) => Piece::Runs { section: *section, run: None, unless: None },
        other => other.clone(),
    };
    pieces.iter().map(one).collect()
}

/// The filled sections with no line, from the index `first`, that hold the `pieces` of the figure on `sheet` that are no whole sections of it: one for each run and each outline.
fn sections_of(pieces: &[Piece], sheet: &Sheet, first: u32) -> Vec<Section> {
    let mut made: Vec<Section> = Vec::new();
    let mut add = |rows: Vec<Arc<Row>>, no_show: Option<Cell>| {
        let next = u32::try_from(made.len()).unwrap_or(u32::MAX).saturating_add(first);
        let mut section = flagged_section(next, true);
        put(&mut section.cells, "NoLine", plain(1.0));
        if let Some(no_show) = no_show {
            put(&mut section.cells, "NoShow", no_show);
        }
        for (held, ix) in rows.iter().zip(1_u32..) {
            section.rows.push(Arc::new(Row { ix: Some(ix), ..Row::clone(held) }));
        }
        made.push(section);
    };
    for piece in pieces {
        match piece {
            Piece::Section(_) => {}
            Piece::Outline(places) => add(outline(places), None),
            Piece::Runs { section, run, unless } => {
                let Some(source) = section_at(sheet, *section) else { continue };
                let no_show = hidden(source, unless.and_then(|other| section_at(sheet, other)));
                let taken = runs(source).into_iter().enumerate().filter(|(at, _)| run.is_none_or(|run| run == *at));
                taken.for_each(|(_, rows)| add(closed(rows), no_show.clone()));
            }
        }
    }
    made
}

/// The `NoShow` of a copy of `source`: its own, and hidden too while `other` is shown.
fn hidden(source: &Section, other: Option<&Section>) -> Option<Cell> {
    let flag = |section: &Section| section.cells.get("NoShow").cloned();
    let own = flag(source).filter(|cell| cell.formula.text().is_some());
    let Some(shown_otherwise) = other.and_then(flag).and_then(|cell| cell.formula.text().map(|text| format!("NOT({text})"))) else { return own };
    let text = match own.as_ref().and_then(|cell| cell.formula.text()) {
        Some(own) => format!("OR({own},{shown_otherwise})"),
        None => shown_otherwise,
    };
    Some(Cell::with_formula(&text, None).with_unit("BOOL"))
}

/// The runs of `section` that draw, each as its rows.
fn runs(section: &Section) -> Vec<Vec<Arc<Row>>> {
    let mut found: Vec<Vec<Arc<Row>>> = Vec::new();
    for held in section.rows.iter() {
        let kind = held.row_type.as_deref().unwrap_or_default();
        match found.last_mut() {
            Some(last) if !matches!(kind, "MoveTo" | "RelMoveTo" | "Ellipse") => last.push(Arc::clone(held)),
            _ => found.push(vec![Arc::clone(held)]),
        }
    }
    found.retain(|rows| rows.len() > 1 || rows.first().is_some_and(|only| only.row_type.as_deref() == Some("Ellipse")));
    found
}

/// The `rows` of a run, with a straight one back to its start where it ends elsewhere, as a handset's outline that ends on the body under it.
fn closed(mut rows: Vec<Arc<Row>>) -> Vec<Arc<Row>> {
    let shares = |row: &Row| row.row_type.as_deref().is_some_and(|kind| kind.starts_with("Rel"));
    let same = |a: &Row, b: &Row, name: &str| {
        let near = number(&a.cells, name).zip(number(&b.cells, name)).is_some_and(|(x, y)| (x - y).abs() < SAME);
        // A formula has no number before the master is worked out.
        near || a.cells.get(name) == b.cells.get(name)
    };
    let (Some(start), Some(end)) = (rows.first(), rows.last()) else { return rows };
    let back = match start.row_type.as_deref() {
        Some("MoveTo") => "LineTo",
        Some("RelMoveTo") => "RelLineTo",
        _ => return rows,
    };
    let meets = shares(start) == shares(end) && same(start, end, "X") && same(start, end, "Y");
    if !meets {
        let last = Row { row_type: Some(Arc::from(back)), ..Row::clone(start) };
        rows.push(Arc::new(last));
    }
    rows
}

/// The rows of the closed outline through `places`, in shares of the box.
fn outline(places: &[(f64, f64)]) -> Vec<Arc<Row>> {
    let ends = places.iter().chain(places.first());
    ends.enumerate()
        .map(|(at, (x, y))| row(0, Some(if at == 0 { "RelMoveTo" } else { "RelLineTo" }), vec![("X", plain(*x)), ("Y", plain(*y))]))
        .collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/master_parts/solid/tests.rs"]
mod tests;
