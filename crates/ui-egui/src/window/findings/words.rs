//! The sentence of each kind of thing the renderer left out or drew by a stand-in, with its count. A count is one text with its forms (`tn!`), and not a noun put in front of
//! the rest, since in most languages the words after the number follow it.

use diacraft_i18n::{tl, tn};
use diacraft_render::SkipKind;

use super::Group;
use super::Group::{Approximate, NotShown};

/// The sentence for what the renderer left out or approximated, and where it goes. `None` for what is no gap.
pub(super) fn describe(kind: SkipKind, n: usize) -> Option<(Group, String)> {
    let n = u64::try_from(n).unwrap_or(u64::MAX);
    match kind {
        SkipKind::Guide => None,
        SkipKind::MetafilePlaceholder
        | SkipKind::MetafileGdiFallback
        | SkipKind::MetafileEmfPlusMisplaced
        | SkipKind::MetafileRecordSkipped
        | SkipKind::MetafileGlyphIndexText
        | SkipKind::MetafileFontMissing
        | SkipKind::MetafileBitmapUndecodable
        | SkipKind::MetafileCutShort
        | SkipKind::MetafileCapReached => describe_metafiles(kind, n),
        SkipKind::PictureUndecoded
        | SkipKind::PictureAdjustment
        | SkipKind::InkNoPicture
        | SkipKind::NoPicture
        | SkipKind::ObjectPlaceholder
        | SkipKind::FrameBudget => describe_objects(kind, n),
        SkipKind::Cancelled
        | SkipKind::LineEndNoDirection
        | SkipKind::ShapeLimit
        | SkipKind::RowLimit
        | SkipKind::WorkLimit
        | SkipKind::OutOfRange
        | SkipKind::GeometryFailed
        | SkipKind::SectionsCut
        | SkipKind::InfiniteLine
        | SkipKind::TextBudget
        | SkipKind::TextCharBudget
        | SkipKind::GlyphsCut
        | SkipKind::MissingGlyphs => describe_pictures_and_work(kind, n),
        SkipKind::CustomLineEnd
        | SkipKind::LineEndMissing
        | SkipKind::TooDeep
        | SkipKind::ViewRefused
        | SkipKind::NoSuchPage
        | SkipKind::Recovered
        | SkipKind::ShapeFailed
        | SkipKind::GeometryRow
        | SkipKind::TextNote
        | SkipKind::FaceStandIn => describe_line_ends(kind, n),
        SkipKind::PatternApproximate
        | SkipKind::CustomPattern
        | SkipKind::DashesTooMany
        | SkipKind::PatternOutsideTable
        | SkipKind::StrokeClamped
        | SkipKind::LineEndApproximate
        | SkipKind::CompoundApproximate
        | SkipKind::GradientApproximate
        | SkipKind::ShadowApproximate
        | SkipKind::ShadowInner
        | SkipKind::BlurFlattened => describe_patterns(kind, n),
        SkipKind::Glow
        | SkipKind::SoftEdges
        | SkipKind::Reflection
        | SkipKind::Bevel
        | SkipKind::Rotation3d
        | SkipKind::Sketch
        | SkipKind::ThemeUnanswered
        | SkipKind::UnsavedUnanswered
        | SkipKind::DanglingLink => describe_effects_and_sketches(kind, n),
        SkipKind::TextAsOutlines => describe_letters(kind, n),
        SkipKind::HiddenDropped => describe_hidden(kind, n),
    }
}

/// The words for the metafile pictures: EMF, WMF and StarView. Those of EMF+ and of glyph numbers or symbol fonts name only the kinds that have them.
fn describe_metafiles(kind: SkipKind, n: u64) -> Option<(Group, String)> {
    Some(match kind {
        SkipKind::MetafilePlaceholder => {
            (NotShown, tn!(n, "{n} picture not shown yet (EMF, WMF or StarView)", "{n} pictures not shown yet (EMF, WMF or StarView)"))
        }
        SkipKind::MetafileGdiFallback => {
            (Approximate, tn!(n, "{n} EMF+ picture drawn from its older half", "{n} EMF+ pictures drawn from their older halves"))
        }
        SkipKind::MetafileEmfPlusMisplaced => (Approximate, tn!(n, "{n} picture played as a plain EMF", "{n} pictures played as a plain EMF")),
        SkipKind::MetafileRecordSkipped => (
            Approximate,
            tn!(
                n,
                "{n} EMF, WMF or StarView picture drawn without some of its records",
                "{n} EMF, WMF or StarView pictures drawn without some of their records"
            ),
        ),
        SkipKind::MetafileGlyphIndexText => (
            Approximate,
            tn!(n, "{n} EMF or WMF picture whose text is glyph numbers, not drawn", "{n} EMF or WMF pictures whose text is glyph numbers, not drawn"),
        ),
        SkipKind::MetafileFontMissing => (
            Approximate,
            tn!(
                n,
                "{n} EMF or WMF picture whose text is in a symbol font DiaCraft cannot find, not drawn",
                "{n} EMF or WMF pictures whose text is in a symbol font DiaCraft cannot find, not drawn"
            ),
        ),
        SkipKind::MetafileBitmapUndecodable => (
            Approximate,
            tn!(
                n,
                "{n} EMF, WMF or StarView picture with a bitmap that could not be read",
                "{n} EMF, WMF or StarView pictures with a bitmap that could not be read"
            ),
        ),
        SkipKind::MetafileCutShort => (
            Approximate,
            tn!(
                n,
                "{n} EMF, WMF or StarView picture cut short by a record of the wrong size",
                "{n} EMF, WMF or StarView pictures cut short by a record of the wrong size"
            ),
        ),
        SkipKind::MetafileCapReached => (
            Approximate,
            tn!(
                n,
                "{n} EMF, WMF or StarView picture cut short because it is bigger than DiaCraft draws",
                "{n} EMF, WMF or StarView pictures cut short because they are bigger than DiaCraft draws"
            ),
        ),
        _ => return None,
    })
}

/// The words for pictures and objects the renderer cannot draw or left out by its work budget.
fn describe_objects(kind: SkipKind, n: u64) -> Option<(Group, String)> {
    Some(match kind {
        SkipKind::PictureUndecoded => {
            (NotShown, tn!(n, "{n} picture that could not be read, shown as a box", "{n} pictures that could not be read, shown as a box"))
        }
        SkipKind::PictureAdjustment => (
            Approximate,
            tn!(
                n,
                "{n} picture drawn without its brightness, contrast or other adjustments",
                "{n} pictures drawn without their brightness, contrast or other adjustments"
            ),
        ),
        SkipKind::InkNoPicture => (NotShown, tn!(n, "{n} handwritten drawing not shown", "{n} handwritten drawings not shown")),
        SkipKind::NoPicture => (NotShown, tn!(n, "{n} picture shape with no picture in them", "{n} picture shapes with no picture in them")),
        // An object the file holds that DiaCraft cannot draw (a table, an embedded object, a 3-D scene, ...), with no picture of its own: its frame is a box with its name.
        SkipKind::ObjectPlaceholder => {
            (NotShown, tn!(n, "{n} object DiaCraft cannot draw, shown as a labeled box", "{n} objects DiaCraft cannot draw, shown as labeled boxes"))
        }
        SkipKind::FrameBudget => (
            NotShown,
            tn!(n, "{n} shape left out because the page took too long to draw", "{n} shapes left out because the page took too long to draw"),
        ),
        _ => return None,
    })
}

/// The words for pictures and other work the renderer left out.
fn describe_pictures_and_work(kind: SkipKind, n: u64) -> Option<(Group, String)> {
    Some(match kind {
        // A picture that was stopped is never shown, so this line is never seen; it has words because every kind does.
        SkipKind::Cancelled => (NotShown, tn!(n, "{n} shape left out because the view moved on", "{n} shapes left out because the view moved on")),
        SkipKind::LineEndNoDirection => (
            NotShown,
            tn!(
                n,
                "{n} line with no length to point along, so its line end is left off",
                "{n} lines with no length to point along, so their line ends are left off"
            ),
        ),
        SkipKind::ShapeLimit => (
            NotShown,
            tn!(
                n,
                "{n} shape left out: the page has more than DiaCraft draws at once",
                "{n} shapes left out: the page has more than DiaCraft draws at once"
            ),
        ),
        SkipKind::RowLimit => (
            NotShown,
            tn!(
                n,
                "{n} shape left out: their outlines are more than DiaCraft builds at once",
                "{n} shapes left out: their outlines are more than DiaCraft builds at once"
            ),
        ),
        // A window's frame has no work budget (a saved file's preview has), so this line is not seen there; it has words because every kind does.
        SkipKind::WorkLimit => (
            NotShown,
            tn!(
                n,
                "{n} shape left out: the page holds more than DiaCraft draws at once",
                "{n} shapes left out: the page holds more than DiaCraft draws at once"
            ),
        ),
        SkipKind::OutOfRange => (NotShown, tn!(n, "{n} shape too far from the page to be drawn", "{n} shapes too far from the page to be drawn")),
        SkipKind::GeometryFailed => (NotShown, tn!(n, "{n} shape whose outline could not be built", "{n} shapes whose outline could not be built")),
        SkipKind::SectionsCut => {
            (NotShown, tn!(n, "{n} shape with more outlines than DiaCraft draws", "{n} shapes with more outlines than DiaCraft draws"))
        }
        SkipKind::InfiniteLine => (NotShown, tn!(n, "{n} line that goes on without end, not drawn", "{n} lines that go on without end, not drawn")),
        SkipKind::TextBudget | SkipKind::TextCharBudget => (
            NotShown,
            tn!(
                n,
                "{n} text block left out: the page has more text than DiaCraft lays out at once",
                "{n} text blocks left out: the page has more text than DiaCraft lays out at once"
            ),
        ),
        SkipKind::GlyphsCut => (NotShown, tn!(n, "{n} long text block cut short", "{n} long text blocks cut short")),
        SkipKind::MissingGlyphs => {
            (NotShown, tn!(n, "{n} text block with letters no installed font can draw", "{n} text blocks with letters no installed font can draw"))
        }
        _ => return None,
    })
}

/// The words for line ends and other drawing the renderer described approximately or left out.
fn describe_line_ends(kind: SkipKind, n: u64) -> Option<(Group, String)> {
    Some(match kind {
        // A custom end is drawn from its master; the renderer notes one only when the master cannot be drawn as a line end and number 4 is drawn instead.
        SkipKind::CustomLineEnd => (
            Approximate,
            tn!(
                n,
                "{n} custom line end drawn as line end number 4, because its master cannot be drawn as a line end",
                "{n} custom line ends drawn as line end number 4, because their masters cannot be drawn as line ends"
            ),
        ),
        SkipKind::LineEndMissing => (
            NotShown,
            tn!(
                n,
                "{n} line end left out, because the drawing no longer has its pattern",
                "{n} line ends left out, because the drawing no longer has their patterns"
            ),
        ),
        SkipKind::TooDeep => (NotShown, tn!(n, "{n} group nested too deeply to draw", "{n} groups nested too deeply to draw")),
        SkipKind::ViewRefused => (NotShown, tl!("The picture was too large to draw at this zoom").to_owned()),
        SkipKind::NoSuchPage => (NotShown, tl!("The page is not in the drawing").to_owned()),
        SkipKind::Recovered => (NotShown, tl!("The page met an internal problem while drawing and may be incomplete").to_owned()),
        SkipKind::ShapeFailed => (
            NotShown,
            tn!(
                n,
                "{n} shape left out because DiaCraft met an internal problem drawing it",
                "{n} shapes left out because DiaCraft met an internal problem drawing it"
            ),
        ),
        SkipKind::GeometryRow => (
            Approximate,
            tn!(n, "{n} piece of an outline skipped or drawn by a fallback rule", "{n} pieces of outlines skipped or drawn by a fallback rule"),
        ),
        SkipKind::TextNote => {
            (Approximate, tn!(n, "{n} text block cut short or laid out approximately", "{n} text blocks cut short or laid out approximately"))
        }
        // The faces are named after the sentence, from the renderer's sample (`from_render`): which the file asks for and what drew it.
        SkipKind::FaceStandIn => (
            Approximate,
            tn!(
                n,
                "{n} text block drawn in a stand-in font, as the font the file names is not on this machine",
                "{n} text blocks drawn in a stand-in font, as the font the file names is not on this machine"
            ),
        ),
        _ => return None,
    })
}

/// The words for patterns, strokes, gradients and shadows the renderer described approximately or left out.
fn describe_patterns(kind: SkipKind, n: u64) -> Option<(Group, String)> {
    Some(match kind {
        SkipKind::PatternApproximate => (Approximate, tn!(n, "{n} patterned fill drawn approximately", "{n} patterned fills drawn approximately")),
        SkipKind::CustomPattern => (
            Approximate,
            tn!(
                n,
                "{n} fill or line drawn solid where the file uses a custom pattern",
                "{n} fills and lines drawn solid where the file uses a custom pattern"
            ),
        ),
        SkipKind::DashesTooMany => (
            Approximate,
            tn!(n, "{n} dashed line drawn solid because the dashes were too fine", "{n} dashed lines drawn solid because the dashes were too fine"),
        ),
        SkipKind::PatternOutsideTable => (
            Approximate,
            tn!(
                n,
                "{n} fill or line drawn solid because the pattern's number is not in the list",
                "{n} fills and lines drawn solid because the pattern's number is not in the list"
            ),
        ),
        SkipKind::StrokeClamped => (
            Approximate,
            tn!(
                n,
                "{n} line wider than DiaCraft draws, drawn at the widest it can",
                "{n} lines wider than DiaCraft draws, drawn at the widest it can"
            ),
        ),
        // The kind of end is always drawn as its own art; what is estimated is its size, where the size class is none.
        SkipKind::LineEndApproximate => {
            (Approximate, tn!(n, "{n} line end drawn at a size DiaCraft had to estimate", "{n} line ends drawn at a size DiaCraft had to estimate"))
        }
        SkipKind::CompoundApproximate => {
            (Approximate, tn!(n, "{n} double or triple line drawn as bands of one line", "{n} double or triple lines drawn as bands of one line"))
        }
        SkipKind::GradientApproximate => (Approximate, tn!(n, "{n} gradient drawn approximately", "{n} gradients drawn approximately")),
        SkipKind::ShadowApproximate => (Approximate, tn!(n, "{n} shadow drawn approximately", "{n} shadows drawn approximately")),
        SkipKind::ShadowInner => (NotShown, tn!(n, "{n} inner shadow left out or drawn narrower", "{n} inner shadows left out or drawn narrower")),
        SkipKind::BlurFlattened => (Approximate, tn!(n, "{n} blurred shadow drawn with a hard edge", "{n} blurred shadows drawn with a hard edge")),
        _ => return None,
    })
}

/// The words for effects, bevels, turns, sketches and themes the renderer described approximately or left out.
fn describe_effects_and_sketches(kind: SkipKind, n: u64) -> Option<(Group, String)> {
    Some(match kind {
        // A glow, soft edges and a reflection are left out where the output cannot hold them or the page asks for too many, and drawn smaller where they are very large.
        SkipKind::Glow => (NotShown, tn!(n, "{n} glow left out or drawn smaller", "{n} glows left out or drawn smaller")),
        SkipKind::SoftEdges => (
            NotShown,
            tn!(n, "{n} shape whose soft edges are left out or drawn narrower", "{n} shapes whose soft edges are left out or drawn narrower"),
        ),
        SkipKind::Reflection => (NotShown, tn!(n, "{n} reflection left out or drawn narrower", "{n} reflections left out or drawn narrower")),
        // A bevel is drawn; this is one that asks for a light or a material there is none of (drawn with the usual ones), one on a turn that is not
        // drawn, or a contour that could not be made.
        SkipKind::Bevel => (Approximate, tn!(n, "{n} bevel not drawn quite as asked", "{n} bevels not drawn quite as asked")),
        // A turn is drawn, but for a perspective view, the lift from the ground and the text on the turned face.
        SkipKind::Rotation3d => (NotShown, tn!(n, "{n} 3-D turn not shown in full yet", "{n} 3-D turns not shown in full yet")),
        // A sketch is drawn; this is one too long for its shape's points, or one the page had no work left for.
        SkipKind::Sketch => (NotShown, tn!(n, "{n} shape drawn without its hand-drawn look", "{n} shapes drawn without their hand-drawn look")),
        SkipKind::ThemeUnanswered => (
            Approximate,
            tn!(n, "{n} cell left with plain colors where the file uses a theme", "{n} cells left with plain colors where the file uses a theme"),
        ),
        SkipKind::UnsavedUnanswered => (
            Approximate,
            tn!(
                n,
                "{n} cell left at their defaults: the page holds more formulas than DiaCraft works out at once",
                "{n} cells left at their defaults: the page holds more formulas than DiaCraft works out at once"
            ),
        ),
        SkipKind::DanglingLink => (
            Approximate,
            tn!(
                n,
                "{n} shape drawn without the master or style the file does not have",
                "{n} shapes drawn without the master or style the file does not have"
            ),
        ),
        _ => return None,
    })
}

/// The words for letters written as outlines.
fn describe_letters(kind: SkipKind, n: u64) -> Option<(Group, String)> {
    Some(match kind {
        // Only an export meets this (the window draws letters as outlines always): the sentence is for a list an export's report is shown in.
        SkipKind::TextAsOutlines => (
            Approximate,
            tn!(
                n,
                "{n} piece of text written as outlines, so it cannot be selected or searched",
                "{n} pieces of text written as outlines, so it cannot be selected or searched"
            ),
        ),
        _ => return None,
    })
}

/// The words for the shapes of hidden layers that a file had no room for.
fn describe_hidden(kind: SkipKind, n: u64) -> Option<(Group, String)> {
    Some(match kind {
        // Only an export to SVG meets this: the sentence is for a list an export's report is shown in.
        SkipKind::HiddenDropped => (
            NotShown,
            tn!(
                n,
                "{n} hidden shape left out of the file, which would have been too large with it",
                "{n} hidden shapes left out of the file, which would have been too large with them"
            ),
        ),
        _ => return None,
    })
}
