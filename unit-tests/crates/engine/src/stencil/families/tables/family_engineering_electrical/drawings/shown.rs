//! What a shape and its members paint: the places of the rows of every shown section.

use diacraft_doc::{CellAddr, Document, Member, Resolver, ShapeRef, SheetRef};
use diacraft_geom::kurbo::{Affine, Point};

/// The places of the rows of one shown section.
#[derive(Debug)]
pub(super) struct Painted {
    /// Whether the section is filled.
    pub(super) filled: bool,
    pub(super) places: Vec<(f64, f64)>,
}

/// What the shape at `at` paints, in shares of its own box.
pub(super) fn shares_of(doc: &Document, at: &ShapeRef) -> Vec<Painted> {
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let (width, height) = (number(&res, &sheet, "Width"), number(&res, &sheet, "Height"));
    let mut out = read(&res, at, Affine::IDENTITY, false);
    for path in &mut out {
        path.places.iter_mut().for_each(|p| *p = (p.0 / width, p.1 / height));
    }
    out
}

/// What the shape at `at` paints, in inches of its page.
pub(super) fn page_places(doc: &Document, at: &ShapeRef) -> Vec<Painted> {
    read(&Resolver::new(doc), at, Affine::IDENTITY, true)
}

fn number(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> f64 {
    value(res, sheet, &CellAddr::direct(name)).unwrap_or(0.0)
}

fn value(res: &Resolver<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<f64> {
    res.resolve(sheet, addr)?.value.cell?.value.as_ref()?.number()
}

/// Adds what the shape at `at` and its members paint; `out` leads from its parent to the wanted coordinates, and the shape's own place is left out unless `placed`.
fn read(res: &Resolver<'_>, at: &ShapeRef, out: Affine, placed: bool) -> Vec<Painted> {
    let sheet = SheetRef::Shape(at.clone());
    let n = |name: &str| number(res, &sheet, name);
    let mirror = |name: &str| if n(name) == 0.0 { 1.0 } else { -1.0 };
    let out = if placed {
        out * Affine::translate((n("PinX"), n("PinY")))
            * Affine::rotate(n("Angle"))
            * Affine::scale_non_uniform(mirror("FlipX"), mirror("FlipY"))
            * Affine::translate((-n("LocPinX"), -n("LocPinY")))
    } else {
        out
    };
    let (width, height) = (n("Width"), n("Height"));
    let pattern = |name: &str| value(res, &sheet, &CellAddr::direct(name)).unwrap_or(1.0) != 0.0;
    let (fills, lines) = (pattern("FillPattern"), pattern("LinePattern"));
    let mut painted = Vec::new();
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let flag = |name: &str| value(res, &sheet, &CellAddr::in_section("Geometry", key.ix, name)).unwrap_or(0.0) != 0.0;
        let filled = fills && !flag("NoFill");
        if flag("NoShow") || !(filled || (lines && !flag("NoLine"))) {
            continue;
        }
        let mut places = Vec::new();
        for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
            let cell = |name: &str| value(res, &sheet, &CellAddr::in_row("Geometry", key.ix, row.key.clone(), name));
            let (Some(x), Some(y)) = (cell("X"), cell("Y")) else { continue };
            let relative = row.row_type.as_deref().is_some_and(|kind| kind.starts_with("Rel"));
            let local = if relative { Point::new(x * width, y * height) } else { Point::new(x, y) };
            let p = out * local;
            places.push((p.x, p.y));
        }
        painted.push(Painted { filled, places });
    }
    for member in res.effective_members(at).unwrap_or_default() {
        let (Member::Local(child) | Member::Omitted(child)) = member;
        painted.extend(read(res, &child, out, true));
    }
    painted
}
