//! **One piece of each of the 24 line patterns**: how its master is stored (no figure in a group, a section for each dash, strokes of no weight), where its marks stand (it begins and
//! ends with half of its long dash, or with half a dot), the dashes and gaps it stands for in a file that has no patterns, and the weight a dropped sample is drawn at.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Master, Owner, Resolver, Section, Shape, ShapeRef, SheetRef};
use diacraft_render::PatternDashes;

use super::{AT, cell, drawing, drop_at};
use crate::stencil::{ensure_master, find_master};
use Part::{Dash, Dot};

/// The 24 patterns, by the end of their ids.
const SHORTS: [&str; 24] = [
    "border",
    "border2",
    "borderx2",
    "center",
    "center2",
    "centerx2",
    "dashdot",
    "dashdot2",
    "dashdotx2",
    "dashed",
    "dashed2",
    "dashedx2",
    "divide",
    "divide2",
    "dividex2",
    "dot",
    "dot2",
    "dotx2",
    "hidden",
    "hidden2",
    "hiddenx2",
    "phantom",
    "phantom2",
    "phantomx2",
];

/// How far a boundary of a mark may be from where the table has it, as a share of the piece: the table's thicknesses are good to half a thickness.
const NEAR: f64 = 0.006;

/// One piece of each plain form from its beginning, a mark and a gap by turns, in thicknesses of the line as the reference application drew them on lines that stretched its pieces; the shares count.
const PLAIN: [(&str, &[f64]); 8] = [
    ("border", &[15.0, 13.5, 1.0, 14.0, 29.5, 13.5, 15.0]),
    ("center", &[37.5, 14.0, 15.5, 14.0, 37.5]),
    ("dashdot", &[15.0, 13.5, 1.0, 13.5, 15.0]),
    ("dashed", &[16.0, 14.5, 16.0]),
    ("divide", &[14.5, 13.5, 1.0, 13.5, 1.0, 13.5, 14.5]),
    ("dot", &[0.5, 13.2, 1.0, 13.2, 0.5]),
    ("hidden", &[8.5, 3.0, 8.5]),
    ("phantom", &[45.0, 16.5, 19.0, 16.5, 19.0, 16.5, 45.0]),
];

/// A mark of a line type, a dash as its share of the repeat.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Dash(f64),
    Dot,
}

/// What one section of a master paints: whether it is a stroke, and where it stands as shares of the piece, with the round ends of a stroke that do not reach the ends of the piece.
#[derive(Clone, Copy, Debug)]
struct Ink {
    stroked: bool,
    from: f64,
    to: f64,
}

/// The line type of `short`, its marks from the first one of a piece, and how many repeats a piece holds. A dash that starts a piece is split over its two ends.
fn marks_of_type(short: &str) -> (&'static [Part], u32) {
    let plain = short.strip_suffix("x2").or_else(|| short.strip_suffix('2')).unwrap_or(short);
    match if short == "phantomx2" { short } else { plain } {
        "border" => (&[Dash(0.29), Dot, Dash(0.29)], 1),
        "center" => (&[Dash(0.63), Dash(0.13)], 1),
        "dashdot" => (&[Dash(0.52), Dot], 1),
        "dashed" => (&[Dash(0.69)], 1),
        "divide" => (&[Dash(0.41), Dot, Dot], 1),
        "dot" => (&[Dot], 2),
        "hidden" => (&[Dash(0.85)], 1),
        "phantom" => (&[Dash(0.51), Dash(0.11), Dash(0.11)], 1),
        "phantomx2" => (&[Dash(0.67), Dash(0.07), Dash(0.07)], 1),
        other => panic!("{other} is no line type"),
    }
}

/// The master of `line-patterns.<short>` and the drawing that holds it.
fn master_of(short: &str) -> (Document, Arc<Master>) {
    let mut doc = Document::new_blank();
    let id = ensure_master(&mut doc, find_master(&format!("line-patterns.{short}")).unwrap()).unwrap();
    let master = Arc::clone(doc.master(id).unwrap());
    (doc, master)
}

/// The top shape of `master` and its members, each with where it is.
fn shapes_of(master: &Master) -> Vec<(ShapeRef, &Shape)> {
    let top = master.shapes.get(0).unwrap();
    let at = ShapeRef::top(Owner::Master(master.id), 0);
    let mut out = vec![(at.clone(), top.as_ref())];
    out.extend(top.children.iter().enumerate().map(|(i, member)| (at.child(u32::try_from(i).unwrap()), member.as_ref())));
    out
}

fn geometry_of(shape: &Shape) -> impl Iterator<Item = &Arc<Section>> {
    shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry")
}

fn number_of(cells: &std::collections::BTreeMap<CellName, Cell>, name: &str) -> Option<f64> {
    cells.get(name).and_then(|cell| cell.value.as_ref()?.number())
}

fn flag(section: &Section, name: &str) -> bool {
    number_of(&section.cells, name).is_some_and(|n| n != 0.0)
}

/// Whether a section draws a line.
fn is_stroked(section: &Section) -> bool {
    !flag(section, "NoLine") && !flag(section, "NoShow")
}

/// Whether a section fills an area.
fn is_filled(section: &Section) -> bool {
    !flag(section, "NoFill") && !flag(section, "NoShow")
}

/// The number the cell `name` of the shape at `at` holds or inherits.
fn resolved(doc: &Document, at: &ShapeRef, name: &str) -> f64 {
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name));
    found.and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()?.number())).unwrap_or(f64::NAN)
}

/// The ink of the marks of `short`, from left to right, and the height of the piece as a share of its width.
fn ink_of(short: &str) -> (Vec<Ink>, f64) {
    let (doc, master) = master_of(short);
    let top = ShapeRef::top(Owner::Master(master.id), 0);
    let (width, height) = (resolved(&doc, &top, "Width"), resolved(&doc, &top, "Height"));
    let thickness = height / width;
    let mut out = Vec::new();
    for (_, shape) in shapes_of(&master) {
        for section in geometry_of(shape) {
            let (stroked, filled) = (is_stroked(section), is_filled(section));
            if !stroked && !filled {
                continue;
            }
            let shares: Vec<f64> = section.rows.iter().filter_map(|row| number_of(&row.cells, "X")).map(|x| x / width).collect();
            let from = shares.iter().copied().fold(f64::INFINITY, f64::min);
            let to = shares.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            // The round ends of a stroke stand out by half the line's thickness. A half dash goes to the end of the piece, where the half of the next piece covers its cap.
            let (from, to) = if stroked {
                (if from > 1.0e-6 { from - thickness / 2.0 } else { 0.0 }, if to < 1.0 - 1.0e-6 { to + thickness / 2.0 } else { 1.0 })
            } else {
                (from, to)
            };
            out.push(Ink { stroked, from, to });
        }
    }
    out.sort_by(|a, b| a.from.total_cmp(&b.from));
    (out, thickness)
}

#[test]
fn a_line_pattern_master_has_no_figure_in_a_group_one_move_in_each_section_and_dashes_of_no_weight() {
    let mut wrong = Vec::new();
    for short in SHORTS {
        let (doc, master) = master_of(short);
        let top = master.shapes.get(0).unwrap();
        if !top.children.is_empty() && geometry_of(top).next().is_some() {
            wrong.push(format!("{short}: the group has a figure of its own"));
        }
        for (at, shape) in shapes_of(&master) {
            for section in geometry_of(shape) {
                let moves = section.rows.iter().filter(|row| row.row_type.as_deref() == Some("MoveTo")).count();
                if moves != 1 {
                    wrong.push(format!("{short}: a section with {moves} MoveTo rows"));
                }
                let weight = resolved(&doc, &at, "LineWeight");
                if is_stroked(section) && weight != 0.0 {
                    wrong.push(format!("{short}: a dash of weight {weight}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn every_piece_begins_and_ends_with_half_of_its_long_dash_or_with_half_a_dot() {
    let mut wrong = Vec::new();
    for short in SHORTS {
        let (ink, thickness) = ink_of(short);
        let (marks, repeats) = marks_of_type(short);
        let (first, last) = (ink.first().unwrap(), ink.last().unwrap());
        // A half dash is half the dash; half a dot is half as long as the piece is high.
        let half = match marks[0] {
            Dash(share) => share / f64::from(repeats) / 2.0,
            Dot => thickness / 2.0,
        };
        for (what, mark, from, to) in [("first", first, 0.0, half), ("last", last, 1.0 - half, 1.0)] {
            if mark.stroked != matches!(marks[0], Dash(_)) || (mark.from - from).abs() > NEAR || (mark.to - to).abs() > NEAR {
                wrong.push(format!("{short}: the {what} mark is {mark:?}, wanted {from:.4} to {to:.4}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_marks_of_a_plain_piece_stand_in_the_order_and_the_shares_of_the_table() {
    let mut wrong = Vec::new();
    for (short, table) in PLAIN {
        let (ink, _) = ink_of(short);
        let total: f64 = table.iter().sum();
        let mut at = 0.0;
        let mut wanted = Vec::new();
        for (i, long) in table.iter().enumerate() {
            if i % 2 == 0 {
                wanted.push((at / total, (at + long) / total));
            }
            at += long;
        }
        let near = |(found, (from, to)): (&Ink, &(f64, f64))| (found.from - from).abs() <= NEAR && (found.to - to).abs() <= NEAR;
        if ink.len() != wanted.len() || !ink.iter().zip(&wanted).all(near) {
            wrong.push(format!("{short}: {ink:?}, wanted {wanted:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_half_and_a_double_form_have_the_dashes_of_their_line_type_in_proportion() {
    let mut wrong = Vec::new();
    for short in SHORTS {
        let (ink, _) = ink_of(short);
        let (marks, repeats) = marks_of_type(short);
        let found: Vec<f64> = ink.iter().filter(|mark| mark.stroked).map(|mark| mark.to - mark.from).collect();
        // The dashes of one piece: the half at each end of the split dash, and the whole ones between.
        let mut wanted: Vec<f64> =
            marks.iter().filter_map(|part| if let Dash(share) = part { Some(share / f64::from(repeats)) } else { None }).collect();
        if let Some(first) = wanted.first().copied() {
            wanted[0] = first / 2.0;
            wanted.push(first / 2.0);
        }
        if found.len() != wanted.len() || found.iter().zip(&wanted).any(|(a, b)| (a - b).abs() > NEAR) {
            wrong.push(format!("{short}: dashes {found:?}, wanted {wanted:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The marks and gaps of one piece in thicknesses of the line, as a `.odg` and a `.drawio` file write them: from the whole dash, the halves put together, a dot as nothing. The path of a dash is a
/// thickness shorter than the dash, and each gap a thickness longer.
fn list_of(short: &str, ratio: f64) -> Vec<f64> {
    let (marks, repeats) = marks_of_type(short);
    let repeat = 1.0 / f64::from(repeats);
    let thickness = 1.0 / ratio;
    let long = |part: &Part| match part {
        Dash(share) => share * repeat,
        Dot => thickness,
    };
    let gap = (repeat - marks.iter().map(long).sum::<f64>()) / f64::from(u32::try_from(marks.len()).unwrap());
    let piece = marks.iter().flat_map(|part| [if let Dash(_) = part { long(part) * ratio - 1.0 } else { 0.0 }, gap * ratio + 1.0]);
    piece.collect::<Vec<f64>>().repeat(repeats as usize)
}

#[test]
fn the_dash_list_of_a_pattern_is_its_whole_dash_and_the_marks_and_gaps_after_it() {
    let mut wrong = Vec::new();
    for short in SHORTS {
        let spec = find_master(&format!("line-patterns.{short}")).unwrap();
        let (doc, master) = master_of(short);
        let found = PatternDashes::of(&doc, master.id).and_then(|dashes| dashes.on_line(1.0 / 72.0, 1.0));
        let wanted = list_of(short, spec.width / spec.height);
        let near = |found: &[f64]| found.len() == wanted.len() && found.iter().zip(&wanted).all(|(a, b)| (a - b).abs() < 0.05);
        if !found.as_deref().is_some_and(near) {
            wrong.push(format!("{short}: {found:?}, wanted {wanted:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_dropped_sample_is_drawn_at_the_weight_that_it_had() {
    // A dash and dot sample is a group, and its dashes keep the weight that the drawing of the group had. A sample of dashes alone had no weight of its own.
    for short in ["border", "dashdot2", "dividex2"] {
        let mut s = drawing("metric");
        let id = drop_at(&mut s, &format!("line-patterns.{short}"), AT);
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        let dashes = doc.shape(&at).unwrap().children.iter().next().unwrap().id;
        let weight = cell(&s, dashes, "LineWeight");
        assert!((weight - 0.75 / 72.0).abs() < 1.0e-9, "{short}: the dashes have the weight {weight}");
    }
    for short in ["center", "dashed", "hidden2", "phantomx2"] {
        let mut s = drawing("metric");
        let id = drop_at(&mut s, &format!("line-patterns.{short}"), AT);
        assert_eq!(cell(&s, id, "LineWeight"), 0.0, "{short}");
    }
}
