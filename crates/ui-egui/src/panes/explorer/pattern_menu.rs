//! The menus of Drawing Explorer's folders of patterns and of a pattern's row: New Pattern..., and Cut, Copy, Paste, Delete, Duplicate, Pattern Properties... and Edit Pattern Shape,
//! and Show ShapeSheet and Rename, which every master has.

use diacraft_i18n::{tc, tl};
use serde_json::{Value, json};

use super::Branch;
use super::tree::Node;
use crate::app::DiacraftApp;
use crate::stencils::PatternUse;
use diacraft_engine::doc::Document;

/// What the menu of a pattern's row or folder is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PatternMenu {
    Folder(PatternUse),
    /// A pattern of the drawing, by the `ID` of its master.
    Pattern(u32),
}

/// What a row of the menu does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PatternChoice {
    New(PatternUse),
    Cut(u32),
    Copy(u32),
    Paste,
    Delete(u32),
    Duplicate(u32),
    Properties(u32),
    /// The pattern opens in a window of its own, as a master does.
    EditShape(u32),
    Sheet(u32),
    Rename(u32),
}

/// A row: what it does, its name in `ui.elements`, its words and whether it can run.
pub(super) type PatternRow = (PatternChoice, &'static str, &'static str, Result<(), String>);

impl PatternMenu {
    /// The menu of `node`; `None` for a row that is no pattern's.
    pub(super) fn of(doc: Option<&Document>, node: Node) -> Option<PatternMenu> {
        match node {
            Node::Branch(branch) => kind_of(branch).map(PatternMenu::Folder),
            Node::Master(id) => {
                let flags = doc?.master(id)?.pattern_flags;
                kind_of(Branch::of_master(flags)).map(|_| PatternMenu::Pattern(id))
            }
            _ => None,
        }
    }
}

impl DiacraftApp {
    /// The rows of `menu`, in their order.
    pub(super) fn pattern_menu_rows(&self, menu: PatternMenu) -> Vec<PatternRow> {
        match menu {
            PatternMenu::Folder(kind) => {
                vec![(PatternChoice::New(kind), "newpattern", tl!("New Pattern..."), self.command_enabled("window.patternProperties"))]
            }
            PatternMenu::Pattern(id) => vec![
                (PatternChoice::Cut(id), "cutpattern", tc!("ribbon", "Cut"), self.pattern_copy_verdict(id)),
                (PatternChoice::Copy(id), "copypattern", tc!("ribbon", "Copy"), self.pattern_copy_verdict(id)),
                (PatternChoice::Paste, "pastepattern", tc!("ribbon", "Paste"), self.pattern_paste_verdict()),
                (PatternChoice::Delete(id), "deletepattern", tc!("ribbon", "Delete"), self.command_enabled("window.deletePattern")),
                (PatternChoice::Duplicate(id), "duplicatepattern", tc!("ribbon", "Duplicate"), self.command_enabled("pattern.duplicate")),
                (PatternChoice::Properties(id), "patternproperties", tl!("Pattern Properties..."), self.command_enabled("window.patternProperties")),
                (PatternChoice::EditShape(id), "editpattern", tl!("Edit Pattern Shape"), self.command_enabled("master.edit")),
                (PatternChoice::Sheet(id), "sheet", tc!("ribbon", "Show ShapeSheet"), Ok(())),
                (PatternChoice::Rename(id), "rename", tl!("Rename"), self.command_enabled("window.explorerRename")),
            ],
        }
    }

    /// Runs what was chosen; `None` for a row that Drawing Explorer does for every master.
    pub(super) fn pattern_chose(&mut self, choice: PatternChoice) -> Option<diacraft_engine::Result<Value>> {
        Some(match choice {
            PatternChoice::New(kind) => self.execute("window.patternProperties", &json!({"kind": kind.word()})),
            PatternChoice::Cut(id) => self.execute("window.deletePattern", &json!({"pattern": id, "cut": true})),
            PatternChoice::Copy(id) => self.copy_pattern(id),
            PatternChoice::Paste => self.paste_patterns(),
            PatternChoice::Delete(id) => self.execute("window.deletePattern", &json!({ "pattern": id })),
            PatternChoice::Duplicate(id) => self.execute("pattern.duplicate", &json!({ "pattern": id })),
            PatternChoice::Properties(id) => self.execute("window.patternProperties", &json!({ "pattern": id })),
            PatternChoice::EditShape(id) => self.execute("master.edit", &json!({"stencil": "document", "master": id})),
            PatternChoice::Sheet(_) | PatternChoice::Rename(_) => return None,
        })
    }

    /// Opens the folder of the patterns of `kind`, so that one just made is seen.
    pub(crate) fn show_pattern_folder(&mut self, kind: PatternUse) {
        self.ui.panes.explorer.set_open(Node::Branch(branch_of(kind)), true);
    }
}

fn kind_of(branch: Branch) -> Option<PatternUse> {
    PatternUse::ALL.into_iter().find(|kind| branch_of(*kind) == branch)
}

fn branch_of(kind: PatternUse) -> Branch {
    match kind {
        PatternUse::Fill => Branch::FillPatterns,
        PatternUse::Line => Branch::LinePatterns,
        PatternUse::End => Branch::LineEnds,
    }
}
