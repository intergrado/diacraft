//! What a restyle changes of a shape: each style cell that differs, with its value in the model (`None`: the cell is gone, so the property is the style's parent's again).

use crate::write::styling::left_out::LineAbove;
use crate::write::styling::stylemap::CellVal;
use crate::write::styling::stylemap::Op;
use crate::write::styling::stylemap::fill_ops;

/// What a restyle changes of a shape: each style cell that differs, with its value in the model (`None`: the cell is gone, so the property is
/// the style's parent's again).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct StyleEdit {
    pub changes: Vec<(&'static str, Option<CellVal>)>,
    /// The numbers the model's line-end cells and `LineWeight` (inches) have, each the shape's own or what its line style gives it: what the attributes of a
    /// line end are worked out from (the width is the mark's spread times `S`, which is the size class's base plus the weight). Set by
    /// [`crate::write::elements::own::decide_line_end`] for an edit that changes a line-end cell.
    pub line: Vec<(&'static str, f64)>,
    /// Whether the shape holds a `LineCap` cell of its own. Set for an edit of a shape of the file.
    pub own_cap: bool,
    /// The line-end cells (`BeginArrow`, `EndArrow`) of the model whose end is one of DiaCraft's filled diamonds (a custom end that names its master), each with the
    /// number of its marker ([`crate::write::splice::styles::markers::DIAMOND`] for the long one): the writer draws that marker and not number 4's, the cell carried all the
    /// same. Set with `line` by [`crate::write::elements::own::decide_line_end`].
    pub diamonds: Vec<(&'static str, u32)>,
    /// The line-end cells (`BeginArrow`, `EndArrow`) whose end has a marker of DiaCraft's own that a style above names, while the shape's own style says its width alone: a new weight writes the marker
    /// and the width in the shape's own style.
    pub widths_alone: Vec<&'static str>,
    /// The four margin cells' values in the model, for the paddings that are written together.
    pub margins: Vec<(&'static str, Option<CellVal>)>,
    /// The `draw:fill` the style must state when the edit sets a fill colour or turns a gradient off and says nothing of `FillPattern`: `solid`, when the
    /// model's fill pattern is 1 (`own::decide_fill` sets it). Without it the style's `draw:fill` stays as the file has it, so a colour set
    /// on a shape whose fill is a gradient, a hatch or a bitmap, or whose styles state no fill at all, was drawn by an ODF reader as it was before
    /// A pattern of 0 is never stated by an edit that does not change it: the file's own `none`, bitmap or hatch stays.
    pub fill_kind: Option<&'static str>,
    /// Whether the model's shadow is visible (`ShdwPattern` 1): the reader gives `ShapeShdwType` 1 with a visible shadow and none with a hidden one, so a type of 1 is written by the
    /// visible shadow alone, and only then (`ops_for`). `None` when the edit does not know, and a type is then carried.
    pub shadow_visible: Option<bool>,
    /// The fill the edit writes as a display form (a gradient or a hatch of DiaCraft's own, `fx::fill_of`): its attributes are put after the cells' own ([`StyleEdit::fx_ops`]),
    /// and the cells that stand for it are written or carried as it says (`ops_for`).
    pub fx: Option<super::super::fx::Fill>,
    /// The fill kind the style must say again (`solid` or `none`) because the shape had a gradient of DiaCraft's own written as a display form and has none now: `draw:fill` then says
    /// `gradient` still, and a program that draws the style would draw the gradient the model no longer has.
    pub fx_off: Option<&'static str>,
    /// The style sheet the shape's three links name now, when they named another: written as the `style:parent-style-name` of its automatic style,
    /// the root's ID (0) taking the parent out.
    pub parent: Option<u32>,
    /// Whether the line has the flat cap that a reader gave it since its file named none, and a style that the edit puts above it names another: the shape's own style says the flat one then.
    pub flat_cap: bool,
    /// What the styles of the written file above the shape's own say of its cap and its corners. Set for an edit that may name a cap.
    pub line_above: LineAbove,
    /// Whether the words of a custom shape break (`fo:wrap-option`), which its own style says where the style sheets above it say another now than its words did in the file.
    pub words_break: Option<bool>,
    /// Whether the words run from top to bottom in the file: the margins and `VerticalAlign` are then written turned with them.
    pub down: bool,
    /// The edit for an element written with its outline or its master as DiaCraft's data, where that differs: a read gives such a shape no margins of its own,
    /// so every side that a read of the file gave is named.
    pub if_drawn: Option<Box<StyleEdit>>,
    /// This edit holds nothing but [`StyleEdit::if_drawn`]: an element that is not drawn is not restyled for it.
    pub only_if_drawn: bool,
}

impl StyleEdit {
    /// Whether the line's cap is the flat one (`LineCap` 1), the form of a dash it draws is the flat form: the cap the edit says (the shape's own, or its line style's, set with `line` by
    /// [`crate::write::elements::own::decide_line_end`]). No cap known is the round one, which the reader and the renderer give a line that says none.
    pub(crate) fn cap_is_flat(&self) -> bool {
        self.line.iter().any(|(name, v)| *name == "LineCap" && *v == 1.0)
    }

    /// `plain` with `drawn` beside it for an element that is drawn, where there is one.
    pub(crate) fn with_drawn(plain: Option<StyleEdit>, drawn: Option<StyleEdit>) -> Option<StyleEdit> {
        let Some(drawn) = drawn else { return plain };
        let only_if_drawn = plain.is_none();
        Some(StyleEdit { if_drawn: Some(Box::new(drawn)), only_if_drawn, ..plain.unwrap_or_default() })
    }

    /// The edit for an element, `drawn` where it is written with its outline or its master as DiaCraft's data.
    pub(crate) fn for_element(&self, drawn: bool) -> Option<&StyleEdit> {
        match &self.if_drawn {
            Some(other) if drawn => Some(other),
            _ => (!self.only_if_drawn).then_some(self),
        }
    }

    /// The attributes that say the display form of the fill, which come after the cells' own and take the place of what they write for the same attributes.
    pub(crate) fn fx_ops(&self) -> Vec<Op> {
        match (self.fx, self.fx_off) {
            (Some(f), _) => f.ops(),
            (None, Some(kind)) => fill_ops(kind),
            (None, None) => Vec::new(),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.changes.is_empty() && self.parent.is_none() && self.fx.is_none() && self.fx_off.is_none()
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/styling/stylemap/style_edit/tests.rs"]
mod tests;
