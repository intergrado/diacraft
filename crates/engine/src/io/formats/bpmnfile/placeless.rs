//! **The name of a shape that the file gives no place**: it stands under its figure, wrapped at 90 units of the diagram, or at its widest word when that is wider. So a long name does
//! not run over its neighbors.

use diacraft_bpmn::model::Kind;
use diacraft_doc::{Cell, CellAddr, ShapeRef};

use super::name_box::NameBox;
use crate::draw::Reader;
use crate::stencil::number_text;

/// How wide, in units of the diagram, the words of a name are at most before they wrap, unless a word is wider.
const ROOM: f64 = 90.0;

/// How the name of a shape comes to stand under its figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Placeless {
    /// The master puts it there.
    Master,
    /// The reader puts it there: the name of a data store, whose master has its own place.
    Reader,
}

impl Placeless {
    /// What becomes of the name of a node of the kind `kind`; `None` for one whose name stands inside its figure, or has no figure.
    pub(super) fn of(kind: &Kind) -> Option<Placeless> {
        match kind {
            Kind::Event { .. } | Kind::Gateway(_) | Kind::Data { .. } | Kind::Message => Some(Placeless::Master),
            Kind::Store => Some(Placeless::Reader),
            Kind::Activity { .. } | Kind::Annotation | Kind::Group => None,
        }
    }
}

/// Asks of the shape at `at`, which holds the words of a name, what wraps them under the figure. A name whose bounds were left unfollowed (`is_left`) stays where the master has it. `unit` is one
/// unit of the diagram in inches.
pub(super) fn place(reader: &Reader<'_>, at: &ShapeRef, how: Placeless, is_left: bool, unit: f64, writes: &mut Vec<(ShapeRef, CellAddr, Cell)>) {
    let moves = how == Placeless::Reader && !is_left;
    let width = NameBox::of(reader.doc(), at).and_then(|names| names.wrapped_width(reader, at, ROOM * unit, moves));
    let mut block: Vec<(&str, String)> =
        width.map(|width| ("TxtWidth", format!("MIN(TEXTWIDTH(TheText),{})", number_text(width)))).into_iter().collect();
    if moves {
        block.extend([
            ("TxtPinY", "Height*0".to_owned()),
            ("TxtLocPinY", "TxtHeight".to_owned()),
            ("TxtHeight", "TEXTHEIGHT(TheText,TxtWidth)".to_owned()),
        ]);
    }
    writes.extend(block.into_iter().map(|(name, formula)| (at.clone(), CellAddr::direct(name), Cell::with_formula(&formula, None).with_unit("IN"))));
}
