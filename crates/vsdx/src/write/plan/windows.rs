//! The windows part of a file that a save goes into: the window settings written into it, the part a file gains, and the namespace of its root.

use diacraft_opc::name::{fold, resolve};
use diacraft_opc::xml::{El, Node};

use crate::ns::{VIS, rel_type};
use crate::write::trees::parts::{CT_WINDOWS, Tree, folder_of, relative_target};
use crate::write::{Plan, R, WriteError};

use super::Body;

impl Plan<'_> {
    /// The windows part. A `Window` row that names a page or a master since taken out is dropped, and **the window settings the model holds
    /// are written into it**: each flag of the model's drawing window that the file's does not hold already is set where the file holds it,
    /// and nothing else of the part changes ([`diacraft_doc::WindowFlags::written`]; a part whose drawing window was dropped gains one, so the settings stay, and a part that held
    /// none, and so no settings, gains the model's drawing window). A drawing whose
    /// settings are those it was read with, and that was not cut, writes the part as it was: nothing is parsed. A model that holds no windows part sets nothing. A file
    /// with no windows part is given one, the model's, when the model holds one. A part that is not a `Windows` the writer can read keeps its bytes, and the save says so.
    pub(super) fn sync_windows(&mut self) -> R<()> {
        let dropping = !(self.removed_pages.is_empty() && self.removed_masters.is_empty());
        // The flags the model holds a value for. They are written where the model's differ from the file's as it was read, or where a cut may have taken the window that held them.
        let wanted = self.doc.window_flags().filter(|w| !w.is_empty());
        let setting = wanted.filter(|w| dropping || self.base.window_flags() != Some(*w));
        if !dropping && setting.is_none() {
            return Ok(());
        }
        let Some(part) = self.windows_part() else { return self.add_windows(setting.is_some()) };
        let Some(bytes) = self.bytes_of(&part) else { return Ok(()) };
        let mut tree = match Tree::parse(&part, bytes) {
            Ok(tree) => tree,
            Err(e) if dropping => return Err(e),
            Err(_) => {
                self.warnings.push(
                    "the window's settings (grid, rulers, guides, connection points) were not saved: the file's windows part is not XML".to_owned(),
                );
                return Ok(());
            }
        };
        let mut changed = false;
        let (pages, masters) = (self.removed_pages.clone(), self.removed_masters.clone());
        let names = |el: &El, attr: &str, gone: &[u32]| el.attr(attr).and_then(|v| v.parse::<u32>().ok()).is_some_and(|id| gone.contains(&id));
        let cut = |w: &El| w.is("Window") && (names(w, "Page", &pages) || names(w, "Master", &masters));
        if dropping {
            let before = tree.root.children.len();
            tree.root.children.retain(|n| !matches!(n, Node::El(w) if cut(w)));
            changed = tree.root.children.len() != before;
        }
        if let Some(flags) = setting {
            if !tree.root.is("Windows") {
                self.warnings
                    .push("the window's settings (grid, rulers, guides, connection points) were not saved: the file's windows part has another root than Windows".to_owned());
            } else {
                let mut root = diacraft_sheetxml::passthrough::raw_element(&tree.root);
                // **A part that holds no drawing window** (it held no settings) is given the model's, the window of a new drawing's part that `window.settings.set` put in,
                // so that the file holds the window the model holds; but not one that names a page or a master taken out: its flags go into a window of their own.
                let model = self.doc.vsdx.as_ref().and_then(|v| v.windows.as_deref());
                let given = model
                    .and_then(|model| diacraft_doc::with_drawing_window(&root, model))
                    .filter(|given| !diacraft_sheetxml::passthrough::to_tree(given).children.iter().any(|n| matches!(n, Node::El(w) if cut(w))));
                let gained = given.is_some();
                if let Some(given) = given {
                    root = given;
                }
                let made = flags.written(&root);
                let set = made.is_some();
                if let Some(made) = made {
                    root = made;
                }
                if gained || set {
                    tree.root = diacraft_sheetxml::passthrough::to_tree(&root);
                    changed = true;
                    self.edited = true;
                }
            }
        }
        if changed {
            let out = tree.bytes(&part)?;
            self.set_part(&part, out, None);
        }
        Ok(())
    }

    /// The windows part that the document part's relationship leads to.
    fn windows_part(&self) -> Option<String> {
        let ty = rel_type(VIS, "windows");
        self.document_rels.iter().find(|r| r.ty == ty && !r.external).and_then(|r| resolve(&self.document_part, &r.target))
    }

    /// A file with no windows part, whose model holds one with settings to write (`setting`): the model's part goes in, `windows.xml` beside the document part (or the next free
    /// name), with the document's relationship to it and its content type.
    fn add_windows(&mut self, setting: bool) -> R<()> {
        let held = self.doc.vsdx.as_ref().and_then(|v| v.windows.as_deref());
        let Some(held) = held.filter(|_| setting) else { return Ok(()) };
        let folder = folder_of(&self.document_part);
        let preferred = format!("{folder}windows.xml");
        let name = if !self.present.contains_key(&fold(&preferred)) && !self.reserved.contains(&fold(&preferred)) {
            preferred
        } else {
            self.fresh_names(folder, "windows", ".xml", 1).pop().ok_or(WriteError::Limit("no part name was left for the windows part"))?
        };
        self.reserved.insert(fold(&name));
        let bytes = Tree::of_kept(held).bytes(&name)?;
        self.set_part(&name, bytes, Some(CT_WINDOWS));
        let document = self.document_part.clone();
        let target = relative_target(&document, &name);
        let rels = self.rels_mut(&document)?;
        let id = rels.next_id();
        rels.add(&id, &rel_type(VIS, "windows"), &target);
        self.edited = true;
        Ok(())
    }

    /// **A windows part that names no namespace is given the format's** after an edit, so that a file a save with that fault made opens again in the program it is for. The reference app refuses the whole
    /// file for such a part. A part with its namespace, a part that is not XML and a part of another root keep their bytes, and so does every part at a save with no edit.
    pub(super) fn mend_windows(&mut self) -> R<()> {
        if !self.edited {
            return Ok(());
        }
        let Some(part) = self.windows_part() else { return Ok(()) };
        let Some(bytes) = self.bytes_of(&part) else { return Ok(()) };
        let Ok(mut tree) = Tree::parse(&part, bytes) else { return Ok(()) };
        if !tree.root.is("Windows") || !tree.declare_namespace() {
            return Ok(());
        }
        let out = tree.bytes(&part)?;
        // A part this save already replaced is replaced again, and is named once in what the save did.
        match self.bodies.get_mut(&fold(&part)) {
            Some(Body::New(made)) => *made = out,
            _ => self.set_part(&part, out, None),
        }
        Ok(())
    }
}
