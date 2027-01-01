//! The shapes the notation figures are built from: boxes, rounded boxes, lines, diamonds, ellipses, tags and pentagons.

use super::RECT;
use crate::stencil::family_general::figure::{E, Path, Pen, f, h, mm, w};

/// `Height` less `length` millimetres of the master's paper.
pub(super) fn below_top(length: f64) -> E {
    f(format!("Height-{}", mm(length)))
}

/// A package as UML draws its folder: the body is the whole box, and a tab of `length` millimetres of
/// paper stands on top of it, from the left side to 0.38 of the width.
pub(super) fn tabbed(pen: &mut Pen, length: f64) {
    let top = f(format!("Height+{}", mm(length)));
    pen.path(rect());
    pen.path(Path::polygon(vec![(E::N(0.0), h(1.0)), (w(0.38), h(1.0)), (w(0.38), top.clone()), (E::N(0.0), top)]));
}

/// The height of a strip of `length` millimetres of the master's paper across the top of the box, never taller than the box.
pub(super) fn strip_height(length: f64) -> String {
    format!("MIN({},Height)", mm(length))
}

/// The foot of the strip of `length` millimetres across the top of the box ([`strip_height`]): where its line stands.
pub(super) fn below_strip(length: f64) -> E {
    f(format!("Height-{}", strip_height(length)))
}

pub(super) fn rect() -> Path {
    Path::shares(&RECT)
}

/// A rectangle whose corners are quarter circles of `radius` (a formula of the shape: its `Rounding` cell), which give way to a box smaller than two of them.
pub(super) fn rounded(radius: &str) -> Path {
    let r = format!("MIN({radius},MIN(Width,Height)*0.5)");
    // The middle of a quarter circle is (1 - sqrt(1/2)) radii in from its corner on each axis.
    let inset = format!("({r})*0.292893218813452");
    let at = |x: String, y: String| (f(x), f(y));
    let (x0, y0) = at(r.clone(), "0".to_owned());
    Path::from(x0, y0)
        .line(f(format!("Width-{r}")), E::N(0.0))
        .arc(at("Width".to_owned(), r.clone()), at(format!("Width-{inset}"), inset.clone()), E::N(1.0))
        .line(w(1.0), f(format!("Height-{r}")))
        .arc(at(format!("Width-{r}"), "Height".to_owned()), at(format!("Width-{inset}"), format!("Height-{inset}")), E::N(1.0))
        .line(f(r.clone()), h(1.0))
        .arc(at("0".to_owned(), format!("Height-{r}")), at(inset.clone(), format!("Height-{inset}")), E::N(1.0))
        .line(E::N(0.0), f(r.clone()))
        .arc(at(r, "0".to_owned()), at(inset.clone(), inset), E::N(1.0))
}

/// A level line from (`x0`, `y`) to (`x1`, `y`), stroked only.
pub(super) fn level(x0: E, x1: E, y: E) -> Path {
    Path::from(x0, y.clone()).line(x1, y).open()
}

pub(super) fn diamond(inset: f64) -> Path {
    Path::polygon(vec![(w(0.5), h(inset)), (w(1.0 - inset), h(0.5)), (w(0.5), h(1.0 - inset)), (w(inset), h(0.5))])
}

/// The ellipse inside the box, `inset` of each side in.
pub(super) fn ellipse(inset: f64) -> Path {
    Path::ellipse((w(0.5), h(0.5)), w(0.5 - inset), h(0.5 - inset))
}

/// The oval of a figure: the ellipse that fills the box. The offset oval process draws two ovals of that shape set off from each other, the lower one first and the upper one over it.
pub(super) fn ovals(id: &str, pen: &mut Pen) {
    if id == "data-flow.oval-process-offset" {
        pen.path(Path::ellipse((w(0.56), h(0.39)), w(0.44), h(0.39)));
        pen.path(Path::ellipse((w(0.44), h(0.61)), w(0.44), h(0.39)));
    } else {
        pen.path(Path::full_ellipse());
    }
}

/// A pentagon tag at the top left of a frame: 20 mm wide and `band` millimetres tall, its right side cut at a slant over the lower 3 mm.
pub(super) fn tag(band: f64) -> Path {
    let top = h(1.0);
    let foot = below_top(band);
    Path::polygon(vec![
        (E::N(0.0), top.clone()),
        (f(mm(20.0)), top),
        (f(mm(20.0)), f(format!("Height-{}", mm(band - 3.0)))),
        (f(mm(17.0)), foot.clone()),
        (E::N(0.0), foot),
    ])
    .open()
}

/// A fragment's tag outline in shares of its own box: a pentagon whose right side is cut at a slant over its lower part, stroked only.
pub(super) fn pentagon() -> Path {
    Path::shares(&[(0.0, 0.0), (0.85, 0.0), (1.0, 0.375), (1.0, 1.0), (0.0, 1.0)]).open()
}
