//! **Test-only drawings that look alike**: one figure in two sizes written in fixed lengths, so that only the places match; one arrow whose head is a fixed length, at two lengths, so that only the writing
//! matches; and a figure of its own. No shipped stencil holds them. Compiled only with the `test-support` feature, as all of [`super`] is.

use std::cell::Cell;

use super::{Installed, hold};
use crate::stencil::catalogue::Catalogue;
use crate::stencil::dress::More;
use crate::stencil::kit::SIDES;
use crate::stencil::{Flag, MasterSpec, Outline, OwnedPath, Seg, StencilSpec, TextBox, fh, fk, fw, tree};

/// The id of the stencil that holds them.
pub const STENCIL: &str = "syn-alike";

/// The figure in a box of 1 by 0.75 inches.
pub const SMALL: &str = "syn-alike.small";
/// The same figure in a box twice as large, its places other fixed lengths.
pub const LARGE: &str = "syn-alike.large";
/// The arrow 1 inch long, its head 0.125 inches.
pub const SHORT: &str = "syn-alike.short-arrow";
/// The same arrow 3 inches long.
pub const LONG: &str = "syn-alike.long-arrow";
/// A triangle, drawn like none of the others.
pub const OTHER: &str = "syn-alike.other";

/// The series of their identities, which no shipped family and no other fixture takes.
const SERIES: u16 = 902;

static MASTERS: [MasterSpec; 5] = [
    master(1, SMALL, "Small House", (1.0, 0.75), small_house),
    master(2, LARGE, "Large House", (2.0, 1.5), large_house),
    master(3, SHORT, "Short Arrow", (1.0, 0.5), arrow),
    master(4, LONG, "Long Arrow", (3.0, 0.5), arrow),
    master(5, OTHER, "Other", (1.0, 0.75), triangle),
];

static STENCILS: [StencilSpec; 1] = [StencilSpec::closed(STENCIL, "Alike Test Shapes", &tree::GENERAL, &MASTERS)];

const fn master(at: u16, id: &'static str, name: &'static str, (width, height): (f64, f64), build: fn() -> Vec<OwnedPath>) -> MasterSpec {
    MasterSpec {
        identity: (SERIES, at),
        more: &More::NONE,
        id,
        name,
        width,
        height,
        outline: Outline::Code { build, text: TextBox::FULL },
        points: &SIDES,
    }
}

/// The closed or open path through `points`, filled when `fill`.
fn path(fill: bool, points: &[(crate::stencil::Co, crate::stencil::Co)]) -> OwnedPath {
    let segs = points.iter().enumerate().map(|(at, &(x, y))| if at == 0 { Seg::Move(x, y) } else { Seg::Line(x, y) }).collect();
    OwnedPath { fill, segs, no_show: Flag::Off, no_line: Flag::Off }
}

/// A house in fixed lengths, `width` by `height` inches.
fn house(width: f64, height: f64) -> Vec<OwnedPath> {
    let point = |x: f64, y: f64| (fk(x * width), fk(y * height));
    vec![path(true, &[point(0.0, 0.0), point(1.0, 0.0), point(1.0, 0.6), point(0.5, 1.0), point(0.0, 0.6), point(0.0, 0.0)])]
}

fn small_house() -> Vec<OwnedPath> {
    house(1.0, 0.75)
}

fn large_house() -> Vec<OwnedPath> {
    house(2.0, 1.5)
}

/// A line along the middle with a head of 0.125 inches, whatever the length.
fn arrow() -> Vec<OwnedPath> {
    let (tip, middle) = (fw(1.0), fh(0.5));
    let back = fw(1.0).plus(fk(-0.125));
    vec![
        path(false, &[(fw(0.0), middle), (tip, middle)]),
        path(false, &[(back, middle.plus(fk(0.0625))), (tip, middle), (back, middle.plus(fk(-0.0625)))]),
    ]
}

fn triangle() -> Vec<OwnedPath> {
    vec![path(true, &[(fw(0.0), fh(0.0)), (fw(1.0), fh(0.0)), (fw(0.5), fh(1.0)), (fw(0.0), fh(0.0))])]
}

/// The catalogue of this stencil alone. Leaks what it makes, as the other fixtures do.
fn build() -> &'static Catalogue {
    Box::leak(Box::new(Catalogue::with_families(&STENCILS, &[])))
}

/// For as long as it lives, the engine of the calling thread reads the stencil [`STENCIL`] and no other. **Make the session after it**, as for [`super::install`].
#[must_use]
pub fn install() -> Installed {
    thread_local! {
        static BUILT: Cell<Option<&'static Catalogue>> = const { Cell::new(None) };
    }
    hold(&BUILT, build)
}
