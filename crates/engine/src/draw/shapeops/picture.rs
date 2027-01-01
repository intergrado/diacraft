//! The pictures of the shapes an operation works on (`docs/commands/draw.md` "What is read of an operand"). A shape of `Type` `Foreign` that shows a bitmap, a
//! metafile or an SVG counts as the rectangle of its box, turned and flipped with it (a crop does not change the box), and the picture goes with the shape. A
//! shape with geometry of its own that shows a picture beside it, such as a position of an organization chart with its photograph, keeps its outline and loses
//! the picture. An operation that removes its shapes does either only where the call says `drop_pictures`. An object of another program, or ink, holds more than
//! its picture and is refused.

use diacraft_doc::{Document, Shape, ShapeRef, ShapeType, SheetRef};
use diacraft_geom::{GeomRow, SectionFlags};
use kurbo::Affine;

use super::operand::{MAX_OPERANDS, Sect, drawn};
use super::{Budget, MERGE, Op, group};
use crate::across::hold::is_odf_object;
use crate::draw::pictures::shown_foreign;
use crate::draw::{Problem, Reader, has_members, scan};

/// The rows of the rectangle of a box.
const BOX_ROWS: usize = 5;

/// What a shape holds that an operation which removes it would lose beside its outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holds {
    Nothing,
    /// The picture of a `Foreign` shape, which stands for its box.
    Picture,
    /// A picture beside geometry of the shape's own.
    Beside,
    /// An object of another program, or ink, which a picture only stands for.
    Object,
}

fn holds(reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) -> Holds {
    let Some(data) = shown_foreign(reader.resolver(), at, shape) else { return Holds::Nothing };
    let foreign = shape.kind == ShapeType::Foreign;
    if foreign && (data.is_object() || is_odf_object(shape)) {
        Holds::Object
    } else if data.picture.is_none() || data.is_object() {
        Holds::Nothing
    } else if foreign {
        Holds::Picture
    } else {
        Holds::Beside
    }
}

/// Whether a picture counts as its box in `op`: an operation that keeps its shapes takes it, one that removes them with `drop_pictures` alone, and Fit Curve, which
/// rewrites a shape's own rows, never.
fn counts(op: Op, drop_pictures: bool) -> bool {
    match op {
        Op::Offset => true,
        Op::FitCurve => false,
        Op::Union | Op::Combine | Op::Fragment | Op::Intersect | Op::Subtract | Op::Join | Op::Trim => drop_pictures,
    }
}

fn no_geometry_words(id: u32) -> String {
    format!(crate::said!("shape {id} is a picture or an embedded object, which has no geometry of its own to work on"), id = id)
}

fn object_words(id: u32) -> String {
    format!(crate::said!("shape {id} is an embedded object or ink, which has no geometry of its own to work on"), id = id)
}

/// Why the `Foreign` shape at `at`, which `id` names, may not take part, if it may not: it takes part as the box of its picture alone.
pub(super) fn alone(reader: &Reader<'_>, id: u32, at: &ShapeRef, shape: &Shape, op: Option<Op>, drop_pictures: bool) -> Option<String> {
    let held = holds(reader, at, shape);
    if held == Holds::Picture && op.is_some_and(|op| counts(op, drop_pictures)) {
        return None;
    }
    Some(match held {
        Holds::Object => object_words(id),
        Holds::Picture if op.is_some_and(Op::deletes) => format!(
            crate::said!(
                "shape {id} is a picture or an embedded object, which has no geometry of its own to work on (a picture counts as its box with `drop_pictures: true`)"
            ),
            id = id
        ),
        Holds::Picture | Holds::Beside | Holds::Nothing => no_geometry_words(id),
    })
}

/// Why `op` may not remove the shape at `at`, if it may not: it holds an object, or a picture that the call does not take.
pub(super) fn lost(reader: &Reader<'_>, id: u32, at: &ShapeRef, shape: &Shape, op: Op, drop_pictures: bool) -> Option<String> {
    if !op.deletes() {
        return None;
    }
    match holds(reader, at, shape) {
        Holds::Object => Some(object_words(id)),
        Holds::Picture if !drop_pictures => alone(reader, id, at, shape, Some(op), false),
        Holds::Beside if !drop_pictures => {
            Some(format!(crate::said!("shape {id} shows a picture, which is removed with `drop_pictures: true` alone"), id = id))
        }
        Holds::Nothing | Holds::Picture | Holds::Beside => None,
    }
}

/// Whether the `Foreign` shape at `at`, a member of a group, takes part, as the box of its picture.
pub(super) fn takes_member(reader: &Reader<'_>, at: &ShapeRef, shape: &Shape, op: Op, drop_pictures: bool) -> bool {
    holds(reader, at, shape) == Holds::Picture && counts(op, drop_pictures)
}

/// Whether the shape at `at` is a picture: a `Foreign` shape whose box stands for it.
pub(super) fn is_picture(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    reader.doc().shape(at).is_some_and(|shape| holds(reader, at, shape) == Holds::Picture)
}

fn size_of(reader: &Reader<'_>, at: &ShapeRef) -> (f64, f64) {
    let sheet = SheetRef::Shape(at.clone());
    (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"))
}

fn is_a_box((width, height): (f64, f64)) -> bool {
    width.abs() > MERGE && height.abs() > MERGE
}

/// Whether the picture at `at` has a box to draw: not one a hidden picture of no size has.
pub(super) fn has_box(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    is_a_box(size_of(reader, at))
}

/// The rectangle of the box of the picture shape `id`, `size` large, carried by `map`: a closed section of four sides that takes the fill. `None` for a box of no
/// size.
pub(super) fn box_section(id: u32, size: (f64, f64), map: Affine, budget: &mut Budget, keep_rows: bool) -> Result<Option<Sect>, Problem> {
    if !is_a_box(size) {
        return Ok(None);
    }
    let too_much =
        || Problem::failed(format!("shape {id} has more geometry than a shape operation reads: {}", crate::said!("too many rows in all the shapes")));
    budget.sections = budget.sections.checked_sub(1).ok_or_else(too_much)?;
    budget.rows = budget.rows.checked_sub(BOX_ROWS).ok_or_else(too_much)?;
    let (width, height) = size;
    let rows = vec![
        GeomRow::MoveTo { x: 0.0, y: 0.0 },
        GeomRow::LineTo { x: width, y: 0.0 },
        GeomRow::LineTo { x: width, y: height },
        GeomRow::LineTo { x: 0.0, y: height },
        GeomRow::LineTo { x: 0.0, y: 0.0 },
    ];
    let paths = drawn(id, &rows, size, map, budget)?;
    let flags = SectionFlags { no_fill: false, no_line: false, no_show: false };
    Ok(Some(Sect { row_count: rows.len(), rows: if keep_rows { rows } else { Vec::new() }, ..Sect::of(Some(0), flags, paths) }))
}

/// How many pictures `op` would remove from page `page` if it ran on the shapes `ids`, the members of groups counted: what the window asks a person about.
pub fn pictures_dropped(doc: &Document, page: u32, op: Op, ids: &[u32]) -> usize {
    if !op.deletes() {
        return 0;
    }
    let ids = scan::distinct(ids);
    if ids.len() > MAX_OPERANDS {
        return 0;
    }
    let Ok((_, found)) = scan::named(doc, page, &ids) else { return 0 };
    let reader = Reader::new(doc);
    let mut dropped = 0_usize;
    let mut count = |at: &ShapeRef, shape: &Shape| {
        dropped = dropped.saturating_add(usize::from(matches!(holds(&reader, at, shape), Holds::Picture | Holds::Beside)));
    };
    for (_, at) in &found {
        let Some(shape) = reader.doc().shape(at) else { continue };
        if has_members(reader.resolver(), at, shape) {
            // A group that holds more than a command takes is refused when it runs, so what was counted of it is of no matter.
            let _ = group::parts_of(&reader, 0, at, Affine::IDENTITY, &mut |at, shape| {
                count(at, shape);
                Ok(())
            });
        } else {
            count(at, shape);
        }
    }
    dropped
}
