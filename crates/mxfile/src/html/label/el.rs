//! The elements this reader follows.

use std::sync::Arc;

use crate::html::css::MONOSPACE;
use crate::html::{RunFmt, Script};

/// The number of kinds of [`El`]: the size of the count of what is open.
pub(super) const EL_COUNT: usize = El::Block as usize + 1;

/// The size of the letters of `h1` to `h6` as a share of the size round the heading.
const HEADING_SIZES: [f64; 6] = [2.0, 1.5, 1.17, 1.0, 0.83, 0.67];

/// The space above and below `h1` to `h6` as a share of the heading's own size.
const HEADING_SPACES: [f64; 6] = [0.67, 0.83, 1.0, 1.33, 1.67, 2.33];

/// The indent of a list, a quotation or a definition, in px.
const INDENT: f64 = 40.0;

/// The elements this reader follows. A kind that is not here is not followed (its tags are skipped and its text is read).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum El {
    B,
    Strong,
    I,
    Em,
    U,
    Ins,
    S,
    Strike,
    Del,
    Sub,
    Sup,
    Font,
    Span,
    A,
    Code,
    Tt,
    Samp,
    Kbd,
    Small,
    Big,
    Div,
    P,
    Heading,
    Blockquote,
    Figure,
    Center,
    Pre,
    Ul,
    Ol,
    Li,
    Dl,
    Dt,
    Dd,
    Table,
    Section,
    Tr,
    Cell,
    /// Any other block: `address`, `article`, `aside`, `details`, `figcaption`, `footer`, `header`, `main`, `nav`, `section` and `summary`.
    Block,
}

impl El {
    /// A block ends the paragraph before it and after it.
    pub(super) fn is_block(self) -> bool {
        matches!(
            self,
            El::Div
                | El::P
                | El::Heading
                | El::Blockquote
                | El::Figure
                | El::Center
                | El::Pre
                | El::Ul
                | El::Ol
                | El::Li
                | El::Dl
                | El::Dt
                | El::Dd
                | El::Table
                | El::Section
                | El::Tr
                | El::Block
        )
    }

    /// What the element gives the format of its text before its own `style` is read.
    pub(super) fn give(self, fmt: &mut RunFmt) {
        match self {
            El::B | El::Strong | El::Heading => fmt.bold = Some(true),
            El::I | El::Em => fmt.italic = Some(true),
            El::U | El::Ins => fmt.underline = Some(true),
            El::S | El::Strike | El::Del => fmt.strike = Some(true),
            El::Sub => fmt.script = Script::Sub,
            El::Sup => fmt.script = Script::Super,
            El::Code | El::Tt | El::Samp | El::Kbd | El::Pre => fmt.family = Some(Arc::from(MONOSPACE)),
            _ => {}
        }
    }

    /// The size of the element's letters as a share of the size round it, when it has one. `level` is that of a heading, 1 to 6.
    pub(super) fn size_share(self, level: usize) -> Option<f64> {
        match self {
            El::Heading => HEADING_SIZES.get(level.saturating_sub(1)).copied(),
            El::Small => Some(1.0 / 1.2),
            El::Big => Some(1.2),
            _ => None,
        }
    }

    /// The `margin` a browser gives the element above and below, as a share of its own size, and at the left and right in px (S-R62): `[top, right, bottom, left]`. A list in a
    /// list and a `dl` in a `dl` (`nested`) have no space of their own.
    pub(super) fn margins(self, level: usize, own_px: f64, nested: bool) -> [f64; 4] {
        let (space, side) = match self {
            El::P | El::Pre => (1.0, 0.0),
            El::Ul | El::Ol | El::Dl => (if nested { 0.0 } else { 1.0 }, 0.0),
            El::Blockquote | El::Figure => (1.0, INDENT),
            El::Heading => (HEADING_SPACES.get(level.saturating_sub(1)).copied().unwrap_or(0.0), 0.0),
            El::Dd => return [0.0, 0.0, 0.0, INDENT],
            _ => (0.0, 0.0),
        };
        let space = space * own_px;
        [space, side, space, side]
    }

    /// The `padding-left` a browser gives the element, in px: that of a list.
    pub(super) fn padding_left(self) -> f64 {
        if matches!(self, El::Ul | El::Ol) { INDENT } else { 0.0 }
    }
}
