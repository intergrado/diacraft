//! The namespace bindings in force as a walk goes over the tags of a part (`xml_scan::scan_tags`): what a name means on the tag read last, and that tag's attributes.

use std::borrow::Cow;
use std::collections::HashMap;

use diacraft_container::xml_scan::{AttrSpan, Tag, tag_attributes};

#[derive(Default)]
pub(super) struct TagNames<'a> {
    pub(super) bytes: &'a [u8],
    /// The URIs bound to each prefix, the innermost last, and the depth and prefix of each binding in the order made.
    bound: HashMap<String, Vec<String>>,
    declared: Vec<(usize, String)>,
    /// The attributes of the tag read last, and where they end.
    spans: Vec<AttrSpan>,
    pub(super) attrs_end: Option<usize>,
}

impl<'a> TagNames<'a> {
    pub(super) fn of(bytes: &'a [u8]) -> Self {
        TagNames { bytes, ..TagNames::default() }
    }

    /// Takes the bindings made at `depth` and deeper out of force.
    pub(super) fn leave(&mut self, depth: usize) {
        while let Some((_, prefix)) = self.declared.pop_if(|(made_at, _)| *made_at >= depth) {
            if let Some(stack) = self.bound.get_mut(&prefix) {
                stack.pop();
            }
        }
    }

    /// Takes the bindings of the elements that have closed out of force, reads the attributes of `tag`, and puts its own bindings in force.
    pub(super) fn declare(&mut self, tag: &Tag<'_>) {
        self.leave(tag.depth);
        let bytes = self.bytes;
        self.spans.clear();
        self.attrs_end = tag_attributes(bytes, tag.start, tag.end, &mut self.spans).map(|parts| parts.attrs_end);
        for span in &self.spans {
            let name = text_of(bytes, span.name);
            let prefix = if name == "xmlns" { Some("") } else { name.strip_prefix("xmlns:") };
            let Some(prefix) = prefix else { continue };
            let uri = crate::package::unescape(bytes.get(span.value.0..span.value.1).unwrap_or_default());
            self.bound.entry(prefix.to_owned()).or_default().push(uri);
            self.declared.push((tag.depth, prefix.to_owned()));
        }
    }

    pub(super) fn uri(&self, prefix: &str) -> Option<&str> {
        self.bound.get(prefix).and_then(|stack| stack.last()).map(String::as_str)
    }

    /// Whether the element `name` is `local` of the namespace `uri` here.
    pub(super) fn is(&self, name: &str, uri: &str, local: &str) -> bool {
        let (prefix, own) = name.split_once(':').unwrap_or(("", name));
        own == local && self.uri(prefix) == Some(uri)
    }

    /// The value of the attribute `local` of the namespace `uri` of the tag read last, and where the value is.
    pub(super) fn attribute(&self, uri: &str, local: &str) -> Option<(String, (usize, usize))> {
        self.spans.iter().find_map(|span| {
            let name = text_of(self.bytes, span.name);
            let (prefix, own) = name.split_once(':')?;
            let value = self.bytes.get(span.value.0..span.value.1).unwrap_or_default();
            (own == local && self.uri(prefix) == Some(uri)).then(|| (crate::package::unescape(value), span.value))
        })
    }
}

fn text_of(bytes: &[u8], (from, to): (usize, usize)) -> Cow<'_, str> {
    String::from_utf8_lossy(bytes.get(from..to).unwrap_or_default())
}
