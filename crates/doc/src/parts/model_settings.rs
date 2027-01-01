//! The `DocumentSettings` that the model made for itself: the Snap & Glue words and the boxes of Protect Document, with no attribute of a file's.

use std::sync::Arc;

use crate::parts::document::Document;
use crate::parts::snap_words::{SETTINGS, is_blank, is_settings, is_word};
use crate::print_header_footer::is_header_footer;
use crate::sheet::raw::{Passthrough, Placed, RawAttrs, RawElement, RawNode, local_name};

/// The boxes of Protect Document that `DocumentSettings` holds, in the order files write them.
const PROTECT_WORDS: [&str; 4] = ["ProtectStyles", "ProtectShapes", "ProtectMasters", "ProtectBkgnds"];

impl Document {
    /// Whether every `DocumentSettings` the document holds was made by the model: no attribute, and no child but a Snap & Glue word, a box of Protect Document or a blank.
    /// `false` for a document with none. A save of a new drawing gives such settings the attributes every file holds.
    pub fn settings_are_made_by_the_model(&self) -> bool {
        let mut found = false;
        for settings in self.passthrough.iter().filter_map(|p| is_settings(&p.node)) {
            found = true;
            if !made_by_the_model(settings) {
                return false;
            }
        }
        found
    }

    /// The document's unknown nodes but the settings the model made for itself.
    pub fn passthrough_without_model_settings(&self) -> Passthrough {
        let kept: Vec<Placed> = self.passthrough.iter().filter(|p| !is_settings(&p.node).is_some_and(made_by_the_model)).cloned().collect();
        Passthrough::from_nodes(kept)
    }

    /// The boxes of Protect Document that the settings hold, each element as it is, in the order files write them.
    pub fn protect_box_elements(&self) -> Vec<RawElement> {
        let Some(settings) = self.passthrough.iter().find_map(|p| is_settings(&p.node)) else { return Vec::new() };
        PROTECT_WORDS
            .iter()
            .filter_map(|word| {
                settings.children.iter().find_map(|child| match child {
                    RawNode::Element(el) if local_name(&el.name) == *word => Some(el.clone()),
                    _ => None,
                })
            })
            .collect()
    }

    /// Takes every unknown node out of the document but the settings that are the drawing's own whatever file it came from: the Snap & Glue words and the
    /// boxes of Protect Document, in an element as the model makes it, and the print header and footer. [`Document::same_but_carried_settings`] does not
    /// compare these.
    pub fn keep_carried_settings_alone(&mut self) {
        let (words, boxes) = (self.snap_words(), self.protect_box_elements());
        let root = self.header_root_attrs();
        let mut kept: Vec<Placed> = self.passthrough.iter().filter(|p| is_header_footer(&p.node, root)).cloned().collect();
        if !boxes.is_empty() {
            let children = boxes.into_iter().map(RawNode::Element).collect();
            kept.insert(0, Placed { after: 0, node: RawNode::Element(RawElement { name: Arc::from(SETTINGS), attrs: RawAttrs::new(), children }) });
        }
        self.passthrough = Passthrough::from_nodes(kept);
        self.set_snap_words(&words);
    }
}

/// Whether settings hold nothing but what the model writes in them: no attribute, and no child but a Snap & Glue word, a box of Protect Document or a blank.
pub(crate) fn made_by_the_model(settings: &RawElement) -> bool {
    settings.attrs.is_empty() && settings.children.iter().all(|child| is_word(child) || is_blank(child) || is_protect_box(child))
}

/// Whether a child of the settings is a box of Protect Document.
pub(crate) fn is_protect_box(node: &RawNode) -> bool {
    matches!(node, RawNode::Element(el) if PROTECT_WORDS.contains(&local_name(&el.name)))
}
