//! The validation part in a save (`crate::validation` reads and builds it).
//!
//! **A save into a file** compares the model's validation with the baseline's ([`diacraft_doc::Validation::says_the_same`]). The same, the part is the original's, byte for byte (and a part
//! the model could not read stays a part held as bytes, which is not this one), unless it is in a form that the reference application does not take ([`refused_by_the_reference`]): then it is
//! written again, once. Different, the part the document's relationship of the type `validation` names is **rewritten** from the model (its relationship and content type as they
//! were), or, when the file has none, a part is **added**: `validation.xml` beside the document part (or the next free name), with the document's relationship to it and its content type. A
//! model whose rule sets and issues were all taken away writes the part with what is left, as a file with an empty one holds. The model writer's (`held.rs`) and a new drawing's (the
//! skeleton, patched like a file) come to the same part.

use diacraft_doc::Properties;
use diacraft_opc::name::{fold, resolve};

use crate::parts::validation::{root, validation_type};
use crate::write::from_model::held::CT_VALIDATION;
use crate::write::trees::parts::{folder_of, relative_target};
use crate::write::{Plan, R, Tree, WriteError};

impl Plan<'_> {
    /// The model's validation against the baseline's: see the module documentation.
    pub(in crate::write) fn validation(&mut self) -> R<()> {
        let (base, doc) = (self.base, self.doc);
        let unchanged = base.validation.says_the_same(&doc.validation);
        if unchanged && !base.validation.properties.as_ref().is_some_and(refused_by_the_reference) {
            return Ok(());
        }
        let ty = validation_type();
        let document = self.document_part.clone();
        // **Only the part the read took as the validation part is rewritten** (`Validation::part`): a relationship of the type leads wherever the file says (to a page, to the document), and a save
        // that wrote the validation over what it leads to would destroy it. With no such part, the validation is a part of its own with a relationship of its own.
        let known = base.validation.part.as_deref().map(fold);
        let found = known.and_then(|known| {
            self.document_rels
                .iter()
                .filter(|r| r.ty == ty && !r.external)
                .filter_map(|r| resolve(&document, &r.target))
                .find(|target| fold(target) == known)
        });
        match found {
            Some(name) => {
                let bytes = Tree::new(root(&doc.validation)).bytes(&name)?;
                self.set_part(&name, bytes, None);
            }
            None if unchanged || doc.validation.is_empty() => return Ok(()),
            None => {
                let folder = folder_of(&document);
                let preferred = format!("{folder}validation.xml");
                let name = if !self.present.contains_key(&fold(&preferred)) && !self.reserved.contains(&fold(&preferred)) {
                    preferred
                } else {
                    self.fresh_names(folder, "validation", ".xml", 1)
                        .pop()
                        .ok_or(WriteError::Limit("no part name was left for the validation part"))?
                };
                self.reserved.insert(fold(&name));
                let bytes = Tree::new(root(&doc.validation)).bytes(&name)?;
                self.set_part(&name, bytes, Some(CT_VALIDATION));
                let target = relative_target(&document, &name);
                let rels = self.rels_mut(&document)?;
                let id = rels.next_id();
                rels.add(&id, &ty, &target);
            }
        }
        // Putting the form right is no edit of the drawing. A signature does not hold after it, though, and the save of a signed file says so.
        self.edited |= !unchanged || self.root_rels.iter().any(|r| r.ty.ends_with("/digital-signature/origin"));
        Ok(())
    }
}

/// Whether the part that these properties were read from is one that the reference application does not take: with no `ShowIgnored` it sets the whole part aside, and with a `Z` after
/// `LastValidated` it says that the drawing was never checked.
fn refused_by_the_reference(read: &Properties) -> bool {
    read.show_ignored.is_none() || read.last_validated.as_deref().is_some_and(|time| time.ends_with('Z'))
}
