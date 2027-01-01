//! The text annotations, their leaders and the groups of the file from their shapes.

use diacraft_bpmn::model::Direction;
use diacraft_bpmn::write::model::{Artifact, Key, Text};
use diacraft_doc::SheetRef;

use super::super::flows::{End, Flows};
use super::super::page_read::PageRead;
use super::super::pools::common;
use super::super::shape_words::{ShapeWords, cut};
use crate::draw::Reader;
use crate::draw::ties::{TARGET, Ties};
use crate::solutions::process::graph::ElementKind;

/// The leader of a text annotation that is tied to something of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Leader {
    /// The annotation, in `ProcessGraph::elements`.
    pub(super) annotation: usize,
    pub(super) to: End,
}

/// The leaders of the text annotations of the page `read` that are tied to something that the file has, in drawing order.
pub(super) fn leaders(reader: &Reader<'_>, read: &PageRead<'_>, flows: &Flows<'_, '_>) -> Vec<Leader> {
    let mut leaders = Vec::new();
    for (annotation, element) in read.graph.elements.iter().enumerate() {
        if element.kind != ElementKind::Annotation || read.stands.element(annotation).is_none() {
            continue;
        }
        let Some(at) = read.at(element.shape) else { continue };
        let tied = Ties::of_sheet(reader, &SheetRef::Shape(at.clone())).targets(TARGET).first().copied();
        let to = tied.and_then(|shape| flows.joined(shape)).filter(|to| *to != End::Element(annotation));
        leaders.extend(to.map(|to| Leader { annotation, to }));
    }
    leaders
}

/// The text annotation of the shape whose words are `words`. `on_cut` is called when its text is too long.
pub(super) fn annotation(words: &ShapeWords<'_, '_>, key: Key, on_cut: impl FnOnce()) -> Artifact {
    Artifact::Annotation { common: common(key, Text::default()), text: cut(&words.name(), on_cut) }
}

/// The group of the shape whose words are `words`. Its text is a value of the category of the file.
pub(super) fn group(words: &ShapeWords<'_, '_>, key: Key, on_cut: impl FnOnce()) -> Artifact {
    Artifact::Group { common: common(key, Text::default()), value: cut(&words.name(), on_cut) }
}

/// The association that has the key `key` and joins two things.
pub(super) fn association(key: Key, source: Key, target: Key, direction: Direction) -> Artifact {
    Artifact::Association { common: common(key, Text::default()), source, target, direction }
}
