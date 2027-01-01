//! The master windows of a session, as a window lists them and asks about them before it closes, and the documents of a session, as a window draws one that is not active.

use std::sync::Arc;

use diacraft_doc::{Document, MasterMark};

use super::{DocId, DocKind};
use crate::Session;
use crate::master_window::title_of;
use crate::session::State;

/// A master window of a session.
#[derive(Clone, Debug)]
pub struct MasterWindow<'a> {
    /// Its id in `document.list`, `master:N`.
    pub id: String,
    /// What the window calls it: the master's name, and the name of what the master belongs to.
    pub title: &'a str,
    /// Whether it has changes that are not in its master (`master.close` with `update` true puts them there).
    pub unsaved: bool,
    /// Whether it is the active document, the one a window shows.
    pub in_front: bool,
    /// Whether its master is one of the drawing's, so that another drawing in the drawing's place takes the window with it. A stencil's stays with its stencil.
    pub of_drawing: bool,
    /// The id of the stencil its master is in, `None` for a master of the drawing.
    pub stencil: Option<&'a str>,
}

impl Session {
    /// The master windows that are open, in the order they were opened. It costs nothing for a session that has none.
    pub fn master_windows(&self) -> impl Iterator<Item = MasterWindow<'_>> {
        self.side.slots.iter().filter(|slot| slot.id.kind() == DocKind::Master).map(|slot| MasterWindow {
            id: slot.id.to_string(),
            title: &slot.info.title,
            unsaved: self.state_of(&slot.id).is_some_and(State::is_unsaved),
            in_front: slot.id == self.side.active,
            of_drawing: slot.info.owner == Some(DocId::Drawing),
            stencil: match &slot.info.owner {
                Some(DocId::Stencil(id)) => Some(id.as_str()),
                _ => None,
            },
        })
    }

    /// The master window of the master of `owner` that has the `ID` `master` and the mark `mark`, if one is open. A window of another
    /// master that had the `ID` is not it.
    pub(crate) fn master_window_of(&self, owner: &DocId, master: u32, mark: &MasterMark) -> Option<DocId> {
        let slot = self.side.slots.iter().find(|slot| {
            slot.id.kind() == DocKind::Master
                && slot.info.owner.as_ref() == Some(owner)
                && slot.info.master == Some(master)
                && slot.info.mark.same(mark)
        });
        slot.map(|slot| slot.id.clone())
    }

    /// What the master is called that the window `id` edits, as its owner has it: the master's part of the window's title. `None` for an id that names no open master window, and for a master
    /// that its owner has no more.
    pub fn master_window_name(&self, id: &str) -> Option<String> {
        let info = self.side_info(&DocId::parse(id).ok()?)?;
        let owner = self.document_of(&info.owner?)?;
        info.master.and_then(|master| owner.master(master)).filter(|master| master.mark.same(&info.mark)).map(|master| title_of(master))
    }

    /// The document with the id `id` in `document.list` (`drawing`, `master:N`, `stencil:ID`), whichever document is active: for a window that shows it beside the active one. It makes none
    /// active, and copies and changes nothing. The same allocation is the same document, unchanged. `None` for a text that names no open document.
    pub fn document_in(&self, id: &str) -> Option<&Arc<Document>> {
        self.state_of(&DocId::parse(id).ok()?).map(|state| &state.doc)
    }
}
