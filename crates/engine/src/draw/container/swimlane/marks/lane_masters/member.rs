//! A member of a part of a flowchart, asked whether it is the heading that DiaCraft gives the part in a file.

use std::sync::Arc;

use diacraft_doc::{Cell, FormulaSlot, Shape, ShapeType, TextPart, Value};

use super::kind::text;
use super::title::Title;

/// The row that says what a member is in its group, and its word for a heading.
pub(super) const STRUCTURE_ROW: &str = "msvStructureType";
pub(super) const HEADING: &str = "Heading";

/// The row that says on which edge of a heading what the group holds begins.
pub(super) const EDGE_ROW: &str = "msvSDContainerHeadingEdge";

/// A member of a part with the member of the part's master that it stands for: a cell it does not hold is that one's.
#[derive(Clone, Copy)]
pub(super) struct Member<'a> {
    pub(super) own: &'a Arc<Shape>,
    held: Option<&'a Shape>,
    /// The `ID` of the master's shape, which a formula of `held` names.
    group: u32,
}

impl<'a> Member<'a> {
    /// The members of `part`, whose master's shape is `held`, in their order.
    pub(super) fn all(part: &'a Shape, held: Option<&'a Shape>) -> impl Iterator<Item = Member<'a>> {
        part.children.iter().map(move |own| {
            let stood_for = |held: &'a Shape| own.master_shape.and_then(|id| held.children.iter().find(|member| member.id == id));
            Member { own, held: held.and_then(stood_for).map(Arc::as_ref), group: held.map_or(0, |held| held.id) }
        })
    }

    fn number(&self, name: &str) -> Option<f64> {
        let of = |shape: &Shape| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
        of(self.own).or_else(|| self.held.and_then(of))
    }

    fn row(&self, name: &str) -> Option<&'a str> {
        text(self.own, name).or_else(|| self.held.and_then(|held| text(held, name)))
    }

    /// Whether the member is the heading of its part, whichever program made it, or the mark of one that was deleted.
    pub(super) fn is_heading(&self) -> bool {
        self.row(STRUCTURE_ROW).is_some_and(|word| word.trim().eq_ignore_ascii_case(HEADING)) || (self.own.del && self.own.master_shape.is_some())
    }

    /// Whether the member is a heading as DiaCraft makes one, wherever it is: it has no words, no figure and no member, and draws nothing.
    pub(super) fn is_bare(&self) -> bool {
        let holds_nothing = |shape: &Shape| {
            let mut sections = shape.sheet.sections.iter();
            shape.children.is_empty() && shape.foreign.is_none() && !has_words(shape) && sections.all(|section| section.name.as_str() == "User")
        };
        self.row(STRUCTURE_ROW) == Some(HEADING)
            && !self.own.del
            && self.own.master.is_none()
            && self.own.kind == ShapeType::Shape
            && holds_nothing(self.own)
            && self.held.is_none_or(holds_nothing)
            && ["FillPattern", "LinePattern"].iter().all(|name| self.number(name) == Some(0.0))
    }

    /// Whether the member stands where `title` is, and says so. A cell that it inherits is worked out for its own part: the master's number is that of the master's size.
    pub(super) fn is_at(&self, title: &Title) -> bool {
        let wanted = title.cells(0);
        let number = |name: &str| {
            let cell = wanted.iter().find(|(wanted, _)| *wanted == name).map(|(_, cell)| cell).filter(|cell| self.inherits(name, cell));
            cell.map_or_else(|| self.number(name), |cell| cell.value.as_ref().and_then(Value::number))
        };
        self.row(EDGE_ROW) == Some(title.edge()) && title.is_the_box_of(number)
    }

    /// Whether the member holds no cell `name` with a value of its own, and its master's has the formula of `wanted`, which names the group as `Sheet.0`.
    fn inherits(&self, name: &str, wanted: &Cell) -> bool {
        let is_empty = self.own.sheet.cell(name).is_none_or(|cell| matches!(cell.formula, FormulaSlot::Inherit) && cell.value.is_none());
        let theirs = self.held.filter(|_| is_empty).and_then(|held| held.sheet.cell(name)?.formula.text());
        theirs.is_some_and(|text| Some(text.replace(&format!("Sheet.{}!", self.group), "Sheet.0!").as_str()) == wanted.formula.text())
    }

    /// Whether each cell that says where the member is, and how long, holds a formula: one that has no such cell of its own has its master's.
    pub(super) fn follows_its_group(&self) -> bool {
        ["PinX", "PinY", "Width"]
            .iter()
            .all(|name| self.own.sheet.cell(name).is_none_or(|cell| matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit)))
    }
}

fn has_words(shape: &Shape) -> bool {
    shape.text.as_ref().is_some_and(|text| text.parts.iter().any(|part| !matches!(part, TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_))))
}
