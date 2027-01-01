//! Every master of the stencils, linked to the `Theme` style: no part that a theme still rounds is cut where another part stands, and no part is squared that meets none, nor is one outline with
//! another part that is. A master that stays sharp (`sharp.rs`) has every corner squared. **The renderer's own
//! rounding says where a corner is cut** (`diacraft_render::round_corners`, and `cut_corners` beside it for a path that holds a curve), and the paths are compared by `kurbo`'s nearest points, not
//! by the code under test.

use std::borrow::Cow;

use diacraft_doc::{Document, Links, Owner, Shape, ShapeRef, ShapeType, SheetRef, Value};
use diacraft_geom::build_paths;
use diacraft_geom::corners::{CutCorner, cut_corners};
use diacraft_native::Limits;
use kurbo::{Affine, BezPath, CubicBez, Line, ParamCurve, ParamCurveNearest, PathEl, Point, Rect, Shape as _, Size, flatten};

use super::super::is_square_notation;
use crate::draw::worked::Worked;
use crate::draw::{Reader, drop_scale};
use crate::stencil::files::BUNDLED_SOURCES;
use crate::stencil::{all_masters, ensure_master, known_master};
use crate::theme::figure_groups::is_reached;
use crate::theme::masters::sharp::stays_sharp;
use crate::theme::masters::{Families, Figures, MasterShape, link, master_shape};

/// One test for each share, so that they run side by side.
macro_rules! shares {
    ($($test:ident => $share:literal),* $(,)?) => {
        $(
            #[test]
            fn $test() {
                sweep($share);
            }
        )*
    };
}

/// The `Theme` style of the drawings here.
const THEME: u32 = 5;

/// The widest radius of a theme or a scheme, in inches.
const WIDEST: f64 = 1.0 / 6.0;

/// The widest line of the Weight menu, in inches: the two edges of a band this narrow belong to one figure.
const WIDEST_LINE: f64 = 1.0 / 12.0;

/// How many tests share the masters.
const SHARES: usize = 16;

/// One painted path of a figure, at the size that the figure has on a page with no drawing scale.
struct Drawn {
    path: BezPath,
    lines: Vec<Line>,
    reach: Rect,
    /// The shape it belongs to: its place among the shapes of the master.
    owner: usize,
    /// Whether it is an edge of a line drawn as an area: filled, with no line, in a shape that is filled with the color of its line.
    band: bool,
}

/// A shape of the master: whether a theme would round it (it draws, and held no `Rounding` before), and whether it holds one now.
struct Part {
    id: u32,
    rounds: bool,
    squared: bool,
}

/// A corner that a rounding cuts: the two sides it takes away, and how far the arc stands off the corner.
struct Cut {
    sides: [Line; 2],
    depth: f64,
}

fn number(shape: &Shape, cell: &str) -> Option<f64> {
    shape.sheet.cell(cell).and_then(|cell| cell.value.as_ref()).and_then(Value::number)
}

/// The places of all the shapes of a master, the groups before their members.
fn places(doc: &Document, master: u32) -> Vec<Vec<u32>> {
    let mut out = Vec::new();
    let mut work: Vec<Vec<u32>> = (0..doc.master(master).unwrap().shapes.len()).map(|at| vec![u32::try_from(at).unwrap()]).collect();
    while let Some(path) = work.pop() {
        let shape = master_shape(doc, &MasterShape { master, path: path.clone() }).unwrap();
        for at in 0..shape.children.len() {
            let mut inside = path.clone();
            inside.push(u32::try_from(at).unwrap());
            work.push(inside);
        }
        out.push(path);
    }
    out
}

/// Each run of `path` by itself.
fn runs(path: &BezPath) -> Vec<BezPath> {
    let mut out: Vec<BezPath> = Vec::new();
    for element in path.elements() {
        if matches!(element, PathEl::MoveTo(_)) || out.is_empty() {
            out.push(BezPath::new());
        }
        out.last_mut().unwrap().push(*element);
    }
    out.retain(|run| run.elements().len() > 1);
    out
}

/// The painted paths of the shape at `path`.
fn drawn(reader: &Reader<'_>, master: u32, path: &[u32], owner: usize, factor: f64) -> Vec<Drawn> {
    let at = ShapeRef { owner: Owner::Master(master), path: path.to_vec() };
    let sheet = SheetRef::Shape(at.clone());
    let size = Size::new(reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let [origin, right, up] = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)].map(|p| reader.to_page(&at, p));
    let place = Affine::new([right.0 - origin.0, right.1 - origin.1, up.0 - origin.0, up.1 - origin.1, origin.0, origin.1]);
    let shape = reader.doc().shape(&at).unwrap();
    let ink =
        shape.sheet.cell("FillForegnd").and_then(|cell| cell.formula.text()).is_some_and(|text| text == "LineColor" || text.ends_with("!LineColor"));
    let mut out = Vec::new();
    for key in reader.resolver().effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let flag = |name: &str| reader.addr_number(&sheet, &diacraft_doc::CellAddr::in_section("Geometry", key.ix, name)) != 0.0;
        if flag("NoShow") || (flag("NoFill") && flag("NoLine")) {
            continue;
        }
        let rows = reader.resolver().effective_rows(&sheet, &key).unwrap_or_default();
        let (rows, _) = reader.worked().geom_rows(&sheet, &key, &rows);
        let Ok(built) = build_paths(&rows, size) else { continue };
        for run in runs(&(Affine::scale(factor) * place * built.stroke)) {
            let (mut lines, mut pen, mut start) = (Vec::new(), Point::ORIGIN, Point::ORIGIN);
            flatten(run.elements().iter().copied(), 1.0e-4, |element| match element {
                PathEl::MoveTo(p) => (pen, start) = (p, p),
                PathEl::LineTo(p) => {
                    lines.push(Line::new(pen, p));
                    pen = p;
                }
                _ => {
                    lines.push(Line::new(pen, start));
                    pen = start;
                }
            });
            out.push(Drawn { reach: run.bounding_box(), path: run, lines, owner, band: ink && flag("NoLine") });
        }
    }
    out
}

/// The corners that the renderer cuts of a path rounded by the widest radius.
fn cuts(path: &BezPath) -> Vec<Cut> {
    if path.elements().iter().any(|element| matches!(element, PathEl::QuadTo(..) | PathEl::CurveTo(..))) {
        let cut = |c: CutCorner| Cut { sides: [Line::new(c.before, c.corner), Line::new(c.corner, c.after)], depth: c.depth };
        return cut_corners(path, WIDEST).into_iter().map(cut).collect();
    }
    let (mut out, mut pen) = (Vec::new(), Point::ORIGIN);
    for element in diacraft_render::round_corners(path, WIDEST).elements() {
        match *element {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => pen = p,
            PathEl::CurveTo(a, b, p) => {
                if let Some(corner) = Line::new(pen, a).crossing_point(Line::new(p, b)) {
                    let depth = CubicBez::new(pen, a, b, p).eval(0.5).distance(corner);
                    out.push(Cut { sides: [Line::new(pen, corner), Line::new(corner, p)], depth });
                }
                pen = p;
            }
            _ => {}
        }
    }
    out
}

/// The distance between two lines.
fn apart(a: Line, b: Line) -> f64 {
    let near = |line: Line, p: Point| line.nearest(p, 1.0e-9).distance_sq.sqrt();
    if a.crossing_point(b).is_some_and(|p| near(a, p) < 1.0e-9 && near(b, p) < 1.0e-9) {
        return 0.0;
    }
    near(a, b.p0).min(near(a, b.p1)).min(near(b, a.p0)).min(near(b, a.p1))
}

/// Whether the two paths are one outline drawn twice.
fn twins(a: &Drawn, b: &Drawn) -> bool {
    let on = |a: &Drawn, b: &Drawn| {
        a.lines
            .iter()
            .flat_map(|line| [line.p0, line.midpoint(), line.p1])
            .all(|p| b.lines.iter().any(|line| line.nearest(p, 1.0e-9).distance_sq.sqrt() <= 1.0e-3))
    };
    on(a, b) && on(b, a)
}

/// Whether `other` stands at a corner of `path` that is cut at least `depth` deep, as near to the sides cut away as two paths that meet, or as two edges of one band, and `margin` more.
fn stands_at_a_cut(path: &Drawn, cuts: &[Cut], other: &Drawn, depth: f64, margin: f64) -> bool {
    let reach = margin + if path.owner == other.owner && path.band && other.band { WIDEST_LINE } else { 1.0e-3 };
    cuts.iter().filter(|cut| cut.depth >= depth).any(|cut| {
        let [before, after] = cut.sides;
        let near = before.bounding_box().union(after.bounding_box()).inflate(reach, reach);
        let meets = |r: Rect| near.x0 <= r.x1 && r.x0 <= near.x1 && near.y0 <= r.y1 && r.y0 <= near.y1;
        meets(other.reach)
            && other.lines.iter().any(|line| meets(line.bounding_box()) && (apart(before, *line) <= reach || apart(after, *line) <= reach))
    }) && !std::ptr::eq(path, other)
}

/// What is wrong with the master `id` of `doc`, called `name`, once a theme reaches it, and whether a part of it was squared.
fn judged(name: &str, mut doc: Document, id: u32) -> (Vec<String>, bool) {
    let wide = is_square_notation(doc.master(id).unwrap()).unwrap_or_else(|| panic!("{name}: a master of ours"));
    let sharp = known_master(doc.master(id).unwrap()).is_some_and(|(_, spec)| stays_sharp(spec.id));
    let places = places(&doc, id);
    let held = |doc: &Document, path: &Vec<u32>| master_shape(doc, &MasterShape { master: id, path: path.clone() }).unwrap().clone();
    let before: Vec<Shape> = places.iter().map(|path| held(&doc, path)).collect();
    // What a theme links: a shape, and a group whose own figure it reaches.
    let draws: Vec<bool> = {
        let worked = Worked::new(&doc);
        let at = |path: &Vec<u32>| ShapeRef { owner: Owner::Master(id), path: path.clone() };
        let links = |path: &Vec<u32>, shape: &Shape| shape.kind == ShapeType::Shape || is_reached(&worked, &at(path), shape);
        let open = |shape: &Shape| !shape.del && matches!(shape.sheet.links.line, None | Some(0));
        places.iter().zip(&before).map(|(path, shape)| open(shape) && links(path, shape)).collect()
    };
    let follow: Families = places
        .iter()
        .zip(&draws)
        .filter(|(_, draws)| **draws)
        .map(|(path, _)| (MasterShape { master: id, path: path.clone() }, [true, false, false]))
        .collect();
    link(&mut doc, &follow, &mut Figures::new(THEME)).unwrap();
    let parts: Vec<Part> = places
        .iter()
        .zip(&before)
        .zip(&draws)
        .map(|((path, was), draws)| {
            let rounds = *draws && was.sheet.cell("Rounding").is_none();
            let now = held(&doc, path);
            assert_eq!(now.sheet.links, Links { line: if *draws { Some(THEME) } else { was.sheet.links.line }, ..was.sheet.links }, "{}", name);
            assert!(rounds || now.sheet.cell("Rounding") == was.sheet.cell("Rounding"), "{}: a Rounding of its own stays", name);
            assert!(!rounds || now.sheet.cell("Rounding").is_none() || number(&now, "Rounding") == Some(0.0), "{}: the 0 is a 0", name);
            Part { id: was.id, rounds, squared: rounds && now.sheet.cell("Rounding").is_some() }
        })
        .collect();
    let reader = Reader::new(&doc);
    let factor = drop_scale::factor_on_plain_page(&doc, id);
    let paths: Vec<Drawn> = places
        .iter()
        .zip(&before)
        .enumerate()
        .filter(|(_, (_, shape))| !shape.del)
        .flat_map(|(owner, (path, _))| drawn(&reader, id, path, owner, factor))
        .collect();
    let mut wrong = Vec::new();
    let mut needed = vec![false; parts.len()];
    let mut same_outline = Vec::new();
    for path in &paths {
        let part = &parts[path.owner];
        if !part.rounds {
            continue;
        }
        let cuts = cuts(&path.path);
        if sharp && !part.squared && cuts.iter().any(|cut| cut.depth >= 0.0045) {
            wrong.push(format!("{}: shape {} is rounded and the master stays sharp", name, part.id));
        }
        for other in &paths {
            let beside = &parts[other.owner];
            // The margins on both sides of the rule's own numbers (0.004 in of depth, 0.001 in of distance or the width of a line) keep the last digits out of the answer.
            if !stands_at_a_cut(path, &cuts, other, 0.0035, 2.0e-4) {
                continue;
            }
            let alike = twins(path, other);
            if alike && beside.rounds {
                same_outline.push([path.owner, other.owner]);
            } else {
                needed[path.owner] = true;
                needed[other.owner] = true;
            }
            let drawn_alike = alike && beside.rounds && !beside.squared;
            if !part.squared && !drawn_alike && stands_at_a_cut(path, &cuts, other, 0.0045, -2.0e-4) {
                wrong.push(format!("{}: shape {} is rounded where shape {} stands", name, part.id, beside.id));
            }
        }
    }
    // A body behind an outline is as square as the outline: each round but the last finds a part more.
    while let Some([_, twin]) = same_outline.iter().flat_map(|&[a, b]| [[a, b], [b, a]]).find(|&[one, twin]| needed[one] && !needed[twin]) {
        needed[twin] = true;
    }
    for (part, needed) in parts.iter().zip(needed) {
        if part.squared && !needed && !wide && !sharp {
            wrong.push(format!("{}: shape {} is squared and meets no other part", name, part.id));
        }
    }
    (wrong, parts.iter().any(|part| part.squared))
}

/// Judges the masters of one share.
fn sweep(share: usize) {
    let (mut wrong, mut squared) = (Vec::new(), 0_usize);
    for spec in all_masters().skip(share).step_by(SHARES) {
        let mut doc = Document::empty();
        let id = ensure_master(&mut doc, spec).unwrap_or_else(|why| panic!("{}: {why}", spec.id));
        let (faults, any) = judged(spec.id, doc, id);
        wrong.extend(faults);
        squared += usize::from(any);
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
    assert!(squared >= 80, "the masters whose parts meet in this share: {squared}");
}

shares! {
    each_part_that_meets_another_is_squared_and_no_other_in_share_0 => 0,
    each_part_that_meets_another_is_squared_and_no_other_in_share_1 => 1,
    each_part_that_meets_another_is_squared_and_no_other_in_share_2 => 2,
    each_part_that_meets_another_is_squared_and_no_other_in_share_3 => 3,
    each_part_that_meets_another_is_squared_and_no_other_in_share_4 => 4,
    each_part_that_meets_another_is_squared_and_no_other_in_share_5 => 5,
    each_part_that_meets_another_is_squared_and_no_other_in_share_6 => 6,
    each_part_that_meets_another_is_squared_and_no_other_in_share_7 => 7,
    each_part_that_meets_another_is_squared_and_no_other_in_share_8 => 8,
    each_part_that_meets_another_is_squared_and_no_other_in_share_9 => 9,
    each_part_that_meets_another_is_squared_and_no_other_in_share_10 => 10,
    each_part_that_meets_another_is_squared_and_no_other_in_share_11 => 11,
    each_part_that_meets_another_is_squared_and_no_other_in_share_12 => 12,
    each_part_that_meets_another_is_squared_and_no_other_in_share_13 => 13,
    each_part_that_meets_another_is_squared_and_no_other_in_share_14 => 14,
    each_part_that_meets_another_is_squared_and_no_other_in_share_15 => 15,
}

/// The masters of the bundled file `stencil`, whose drawings are pictures of many small paths.
fn sweep_bundled(stencil: &str, least: usize) {
    let source = BUNDLED_SOURCES.iter().find(|source| source.id == stencil).expect("a bundled stencil");
    let mut masters = Vec::new();
    crate::nativefile::read_stencil(Cow::Borrowed(source.bytes), &Limits::default(), &mut |_, _, master| masters.push(master.clone())).unwrap();
    let (mut wrong, mut squared) = (Vec::new(), 0_usize);
    for master in masters {
        let mut doc = Document::empty();
        let (id, name) = (master.id, master.name.as_deref().unwrap_or("a master with no name").to_owned());
        doc.masters.push(master);
        let (faults, any) = judged(&name, doc, id);
        wrong.extend(faults);
        squared += usize::from(any);
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
    assert!(squared >= least, "the masters whose parts meet: {squared}");
}

#[test]
fn each_part_that_meets_another_is_squared_and_no_other_in_the_flowers_the_field_crops_and_the_fruit() {
    sweep_bundled("crops-flowers", 10);
    sweep_bundled("crops-field-fibre", 10);
    sweep_bundled("crops-fruit", 18);
}

#[test]
fn each_part_that_meets_another_is_squared_and_no_other_in_the_kitchen_garden() {
    sweep_bundled("crops-kitchen-garden", 70);
}

#[test]
fn each_part_that_meets_another_is_squared_and_no_other_in_the_vegetables() {
    sweep_bundled("crops-vegetables", 80);
}

#[test]
fn each_part_that_meets_another_is_squared_and_no_other_in_the_electrical_clipart() {
    sweep_bundled("residential-electrical-clipart", 6);
}
