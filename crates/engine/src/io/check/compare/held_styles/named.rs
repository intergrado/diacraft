//! The automatic styles that one part of a file names, by what names them.

use std::collections::HashSet;

use diacraft_doc::{OdfParagraph, RawElement, Shape};

use super::elements;

/// The automatic styles that `content.xml` or `styles.xml` names.
#[derive(Default)]
pub(in super::super) struct Named<'d> {
    /// By its shapes, paragraphs and runs: each style by its kind and name.
    pub(super) by_shapes: HashSet<(&'static str, &'d str)>,
    /// By the markup kept as it was, whatever the kind.
    pub(super) by_markup: HashSet<&'d str>,
}

impl<'d> Named<'d> {
    /// Notes what a shape names, but for its text, and gives the elements it was read with.
    pub(super) fn shape(&mut self, shape: &'d Shape) -> impl Iterator<Item = &'d RawElement> + use<'d> {
        let own = shape.ext.get().map(|ext| &ext.odf);
        self.by_shapes.extend(own.and_then(|odf| odf.style_name.as_deref()).map(|name| ("graphic", name)));
        self.by_shapes.extend(own.and_then(|odf| odf.kept.raw.get("draw:text-style-name")).map(|name| ("paragraph", name)));
        let foreign = shape.foreign.as_deref().and_then(|foreign| foreign.ext.get()).map(|ext| &ext.odf);
        let text = shape.text.as_deref().and_then(|text| text.ext.get()).map(|ext| &ext.odf.kept);
        [own.map(|odf| &odf.kept), foreign, text].into_iter().flatten().flat_map(elements)
    }

    /// Notes what a paragraph and its runs name, and gives the elements they were read with.
    pub(super) fn paragraph(&mut self, paragraph: &'d OdfParagraph) -> impl Iterator<Item = &'d RawElement> + use<'d> {
        self.by_shapes.extend(paragraph.style.name.as_deref().map(|name| ("paragraph", name)));
        self.by_shapes.extend(paragraph.runs.iter().filter_map(|run| run.style.name.as_deref()).map(|name| ("text", name)));
        let lists = paragraph.levels.iter().flat_map(|level| [level.list.as_deref(), level.item.as_deref()]);
        let runs = paragraph.runs.iter().map(|run| run.element.as_deref());
        std::iter::once(paragraph.element.as_deref()).chain(lists).chain(runs).flatten()
    }

    /// Whether anything names the style `name` of the kind `kind`.
    pub(super) fn names(&self, kind: &str, name: &str) -> bool {
        self.by_markup.contains(name) || self.by_shapes.contains(&(kind, name))
    }

    /// Adds what `other` names, of the names in `asked`.
    pub(super) fn add(&mut self, other: &Named<'_>, asked: &HashSet<&'d str>) {
        self.by_shapes.extend(other.by_shapes.iter().filter_map(|(kind, name)| Some((*kind, *asked.get(*name)?))));
        self.by_markup.extend(other.by_markup.iter().filter_map(|name| asked.get(*name)));
    }
}
