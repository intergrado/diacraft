//! One button of an action tag, as a frame shows it.

use std::rc::Rc;

use diacraft_engine::draw::actions::{ActionTag, PageTag, SheetTag};
use egui::{Id, Rect};

/// One button.
#[derive(Clone)]
pub(super) struct Button {
    pub(super) of: Of,
    pub(super) rect: Rect,
}

/// The tag a button is of.
#[derive(Clone)]
pub(super) enum Of {
    /// A tag of a shape.
    Shape(Rc<PageTag>),
    /// A tag of the page's own sheet.
    Page(Rc<SheetTag>),
}

/// Whose tag: the shape that holds it, or `None` for the page's own sheet, and the row's name.
pub(super) type Asked = (Option<u32>, String);

impl Button {
    pub(super) fn tag(&self) -> &ActionTag {
        match &self.of {
            Of::Shape(tag) => &tag.tag,
            Of::Page(own) => &own.tag,
        }
    }

    /// The shape that holds the tag, `None` for a tag of the page.
    pub(super) fn shape(&self) -> Option<u32> {
        match &self.of {
            Of::Shape(tag) => Some(tag.shape),
            Of::Page(_) => None,
        }
    }

    /// Whether the button is that of the tag `asked`.
    pub(super) fn is(&self, asked: &Option<Asked>) -> bool {
        asked.as_ref().is_some_and(|(shape, row)| *shape == self.shape() && *row == self.tag().row)
    }

    /// The widget's `Id`.
    pub(super) fn id(&self) -> Id {
        Id::unique(("action_tag", self.shape(), &self.tag().row))
    }

    /// The name of the button for the control channel: `action_tag.<shape>.<row>`, with `page` for the page's own.
    pub(super) fn name(&self) -> String {
        match self.shape() {
            Some(shape) => format!("action_tag.{shape}.{}", self.tag().row),
            None => format!("action_tag.page.{}", self.tag().row),
        }
    }
}
