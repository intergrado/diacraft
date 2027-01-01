//! One stencil.

use diacraft_i18n::{context_text, nc_};

use super::{Kind, MasterInfo, tree};

/// The most masters the AutoConnect strip shows.
pub const OFFERED: usize = 4;

/// The id of the Document Stencil, the drawing's own masters read as a stencil.
pub(crate) const DOCUMENT: &str = "document";

/// The Document Stencil's title as the engine writes it, in English, which a program reads.
pub(crate) const DOCUMENT_TITLE: &str = nc_!("ribbon", "Document Stencil");

/// One stencil.
#[derive(Clone, Debug, PartialEq)]
pub struct StencilInfo {
    pub id: String,
    pub name: String,
    /// A stencil of the engine's own, which stays; `false` for one opened from a file, which can be closed.
    pub builtin: bool,
    /// What the More Shapes menu files it under (`stencil.list`'s `category`); `None` for a stencil file, and for a list that names none.
    pub category: Option<String>,
    /// The folders it stands in, from the category down (`stencil.list`'s `category_path`; [`tree::path_of`]); none for a stencil file and a gathering.
    pub folders: Vec<tree::FolderRef>,
    /// The other folders it stands in too, each from its category down (`stencil.list`'s `also_paths`; `tree::also_of`).
    pub also: Vec<Vec<tree::FolderRef>>,
    pub masters: Vec<MasterInfo>,
    /// The stencil's pattern masters that are no shape to drop (`stencil.list`'s `patterns`): the fill and line pattern lists offer them while the stencil is open,
    /// and the Shapes window shows none of them.
    pub patterns: Vec<MasterInfo>,
    /// What the stencil is: one of the engine's (or a file's), or one the window makes of the masters of several.
    pub kind: Kind,
    /// How many of `masters`, from the first, are the stencil's Quick Shapes (above its divider): `stencil.quick`'s group, which the window puts first.
    pub quick: usize,
    /// Whether the drawing set the stencil's Quick Shapes (an empty group is then shown with its hint, and Reset Stencil has something to undo).
    pub customized: bool,
    /// Whether the stencil is open for editing (`stencil.list`'s `editable`).
    pub editable: bool,
    /// Whether it has changes that are not saved (`unsaved`), which its title marks.
    pub unsaved: bool,
}

impl StencilInfo {
    /// Whether the stencil is a window's own gathering (its masters are not its own).
    pub fn is_gathered(&self) -> bool {
        self.kind != Kind::Normal
    }

    /// The name the window shows. That of the Document Stencil, and that of Quick Shapes, the window's own gathering, are words of the window; every other name stays as it is.
    pub(crate) fn shown_name(&self) -> &str {
        match (self.id.as_str(), self.kind) {
            (DOCUMENT, _) => document_stencil_title(),
            (_, Kind::Quick) => diacraft_i18n::text(&self.name),
            _ => &self.name,
        }
    }

    /// The masters the AutoConnect strip offers from this stencil (`stencil.quick`'s `offer`): at most [`OFFERED`] of the Quick Shapes it may offer
    /// (no connector, no part of a structure, nothing of a stencil that does not feed it), and **the stencil's first ones it may when it has none**. A gathering offers the first it may.
    /// None for a stencil that feeds the strip nothing: the flyout then takes the next stencil's (`DiacraftApp::autoconnect_offer`).
    pub fn offer(&self) -> Vec<&MasterInfo> {
        let fed = |m: &&MasterInfo| !m.one_d && m.autoconnect;
        let first: Vec<&MasterInfo> = self.masters.iter().take(self.quick).filter(fed).take(OFFERED).collect();
        if first.is_empty() { self.masters.iter().filter(fed).take(OFFERED).collect() } else { first }
    }
}

/// The Document Stencil's title in the window's language: the ribbon's words for it.
pub(crate) fn document_stencil_title() -> &'static str {
    context_text("ribbon", DOCUMENT_TITLE)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/stencil_info/tests.rs"]
mod tests;
