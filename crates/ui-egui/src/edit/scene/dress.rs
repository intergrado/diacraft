//! What the cells of a shape say of its fill and its line, for a picture that tells shapes apart by them: a master's tile.

mod tone;

pub use tone::Tone;

use diacraft_engine::doc::{Document, Owner, Resolver, SheetRef};
use diacraft_engine::draw::worked::Worked;

use super::{Scene, look_number};

/// How clear a fill may be, 0 to 1, for nothing to be seen through it.
const OPAQUE: f64 = 0.005;

/// What a shape's fill puts on the paper.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cover {
    /// No fill, or one that is wholly clear.
    Clear,
    /// One colour, as it looks on white paper.
    Solid(Tone),
    /// A hatch, a gradient or a master as the pattern.
    Mixed,
}

/// What the cells of a shape say of its fill and its line. A tile's scene alone reads them ([`Scene::build_all`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dress {
    pub cover: Cover,
    /// Whether white paper shows the fill: not where there is none, and not one of the paper's own white.
    pub shows: bool,
    /// Whether the page shows through the fill: one of a colour that is partly clear.
    pub see_through: bool,
    /// `LinePattern`: 0 no line, 1 solid, 2 to 23 a pattern of the table, 254 a master.
    pub pattern: u8,
    /// `LineWeight`, in paper inches.
    pub weight: f64,
    /// How many bands the line is drawn as (`CompoundType`): 1, 2 for a double line and 3 for a triple one.
    pub bands: u8,
    /// `BeginArrow` and `EndArrow`: 0 for none, 1 to 45, or 254 for a master.
    pub ends: (u8, u8),
}

impl Dress {
    /// A shape of which nothing was read: what fills it is taken to show.
    pub const UNREAD: Dress = Dress { cover: Cover::Clear, shows: true, see_through: false, pattern: 1, weight: 0.0, bands: 1, ends: (0, 0) };

    /// What the cells of the shape at `sheet` say. A shape with no colour for its fill is filled white.
    pub(super) fn read(doc: &Document, res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef) -> Dress {
        let n = |name: &str| look_number(res, worked, sheet, name, 0.0);
        let byte = |number: f64| if (0.0..=255.0).contains(&number) { number.round() as u8 } else { 0 };
        let (cover, shows) = cover_of(doc, sheet, &n);
        Dress {
            cover,
            shows,
            see_through: matches!(cover, Cover::Solid(_)) && n("FillForegndTrans") > OPAQUE,
            pattern: byte(n("LinePattern")),
            weight: n("LineWeight").max(0.0),
            bands: match byte(n("CompoundType")) {
                1..=3 => 2,
                4 => 3,
                _ => 1,
            },
            ends: (byte(n("BeginArrow")), byte(n("EndArrow"))),
        }
    }
}

/// The fill of the shape at `sheet`, whose numbers `n` reads, and whether it shows on white paper: a pattern or a gradient does, and so does a solid colour that is neither the paper's white nor
/// wholly clear.
fn cover_of(doc: &Document, sheet: &SheetRef, n: &dyn Fn(&str) -> f64) -> (Cover, bool) {
    let pattern = n("FillPattern");
    if pattern == 0.0 {
        return (Cover::Clear, false);
    }
    if pattern != 1.0 || n("FillGradientEnabled") != 0.0 {
        return (Cover::Mixed, true);
    }
    let clear = n("FillForegndTrans");
    if clear >= 0.995 {
        return (Cover::Clear, false);
    }
    let tone = Tone::of(doc, sheet, "FillForegnd").unwrap_or(Tone::PAPER);
    (Cover::Solid(tone.on_paper(1.0 - clear.clamp(0.0, 1.0))), !tone.is_paper())
}

/// Whether the fill of the shape at `sheet` shows on white paper ([`Dress::shows`]).
pub(super) fn fill_shows(doc: &Document, res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef) -> bool {
    cover_of(doc, sheet, &|name| look_number(res, worked, sheet, name, 0.0)).1
}

/// The colour of the line of the shape `id` of `scene`'s page; `None` for a shape that is not there and a cell that holds no colour.
pub(crate) fn line_tone(scene: &Scene, id: u32) -> Option<Tone> {
    let at = scene.doc.find_shape(Owner::Page(scene.page), id)?;
    Tone::of(&scene.doc, &SheetRef::Shape(at), "LineColor")
}
