//! How a text stands on its sheet: what it is set as, how far in, and what it stands with.

use diacraft_report::{Anchor, TextKind};

use super::band::Column;
use super::sheet::{Part, Tag};
use super::style::Role;

/// How far one level of a list stands in from the level above, in inches, and so how far a mark is from its text.
pub(super) const INDENT: f64 = 0.25;

/// How a text stands on its sheet.
pub(super) struct Stand {
    pub(super) tag: Tag,
    pub(super) role: Role,
    /// The room before the text, on the side where it begins, in inches.
    pub(super) indent: f64,
    /// The room above the text, in thousandths of a point.
    pub(super) before: u32,
    /// Whether the text is a heading: it stands with what follows it.
    pub(super) heading: bool,
    /// Whether the text starts a sheet.
    pub(super) starts: bool,
    /// Whether the text stands on a sheet turned on its side.
    pub(super) turned: bool,
    pub(super) anchor: Option<Anchor>,
    /// The bullet or number of a list item, its `x` counted from the side where the text begins.
    pub(super) mark: Option<Column>,
}

impl Stand {
    /// A text set as `role` with `before` above it, over the whole width of an upright sheet.
    pub(super) fn new(tag: Tag, role: Role, before: u32) -> Stand {
        Stand { tag, role, indent: 0.0, before, heading: false, starts: false, turned: false, anchor: None, mark: None }
    }

    /// The heading `level` of the block `tag.block`, or of the front.
    pub(super) fn heading(block: usize, level: u8) -> Stand {
        let before = match level {
            1 => 18_000,
            2 => 16_000,
            3 => 12_000,
            _ => 10_000,
        };
        Stand { heading: true, ..Stand::new(Tag { block, part: Part::Heading(level) }, Role::Heading(level), before) }
    }

    /// The text of kind `kind` in the block `block`, without the mark of an item, which only a layout can place.
    pub(super) fn of(block: usize, kind: &TextKind) -> Stand {
        let new = |part: Part, role: Role, before: u32| Stand::new(Tag { block, part }, role, before);
        match kind {
            TextKind::Paragraph => new(Part::Paragraph, Role::Body, 6_000),
            TextKind::Heading { level, anchor, .. } => Stand { starts: starts_sheet(kind), anchor: anchor.clone(), ..Stand::heading(block, *level) },
            TextKind::Quote => Stand { indent: INDENT, ..new(Part::Quote, Role::Quote, 6_000) },
            TextKind::Code => new(Part::Code, Role::Code, 6_000),
            TextKind::ListItem { level, .. } | TextKind::ListMore { level } => {
                Stand { indent: INDENT * (f64::from(*level) + 1.0), ..new(Part::ItemBody { level: *level }, Role::Body, 3_000) }
            }
        }
    }
}

/// Whether a text of the kind `kind` starts a sheet: a listed heading of level 1 does.
pub(super) fn starts_sheet(kind: &TextKind) -> bool {
    matches!(kind, TextKind::Heading { level: 1, listed: true, .. })
}
