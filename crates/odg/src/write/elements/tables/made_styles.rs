//! A style that says the size of a row or a column of a table that a save writes, made from what the drawing keeps of the style the row or the column named.

use diacraft_doc::{KeptStyle, RawAttrs, RawElement, RawNode, local_name};

use super::rows::written;
use crate::table::kept_tracks::{Track, attribute, kept_style, properties, size_of};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::kept::{Bindings, declare_into};
use crate::write::markup::scan::{Fam, PartKind};
use crate::write::model::kept_styles::KeptStyles;
use crate::write::styling::styles::Written;

/// The size that a style made here says, in whole hundredths of a millimetre, and the name it takes.
#[derive(Clone, Copy)]
struct Made<'a> {
    name: &'a str,
    size: i64,
}

impl Editor<'_, '_> {
    /// Whether the style `named` of a track says the size `wanted`, and no other program fits it.
    pub(super) fn track_says(&self, track: &Track, named: Option<&str>, wanted: i64) -> bool {
        let styles = self.doc.ext.get().map(|data| data.odf.styles.as_slice()).unwrap_or_default();
        let found = named.and_then(|name| kept_style(styles, track, name, self.part == PartKind::Styles));
        found.is_some_and(|(_, style)| size_of(styles, track, &style.element) == Some(wanted) && !fitted(track, &style.element))
    }

    /// The name of an automatic style that says `wanted` for a row or a column that named `named`, made once for a save; `None` when the style cannot be written in the part.
    pub(super) fn track_style(&mut self, track: &Track, named: Option<&str>, wanted: i64) -> Result<Option<String>, WriteError> {
        let key = (track.family, named.map(str::to_owned), wanted);
        if let Some(name) = self.row_styles.made.get(&key) {
            return Ok(Some(name.clone()));
        }
        let name = self.free_style_name(track.names)?;
        let scope = self.book.as_ref().and_then(|book| book.auto.as_ref()).map_or(0, |auto| auto.scope);
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let doc = self.doc;
        let odf = doc.ext.get().map(|data| &data.odf);
        let styles = odf.map(|odf| odf.styles.as_slice()).unwrap_or_default();
        let element = made_style(styles, track, (named, self.part == PartKind::Styles), Made { name: &name, size: wanted }, &pfx.style);
        let mut bound = Bindings::new();
        for attrs in odf.into_iter().flat_map(|odf| KeptStyles::roots(self.part, odf)) {
            declare_into(&mut bound, attrs.iter());
        }
        let Some(text) = self.style_element(&element, [&bound], &pfx)? else {
            self.texts.style_attributes_left = self.texts.style_attributes_left.saturating_add(1);
            return Ok(None);
        };
        self.work.charge_style_copy(text.len(), self.limits)?;
        self.put_style(text)?;
        if let Some(book) = self.book.as_mut() {
            book.names.make(&name);
            book.written.push(Written { name: name.clone(), family: Fam::Other, attrs: Vec::new(), prop: 0 });
        }
        self.row_styles.names.insert(name.clone());
        self.row_styles.made.insert(key, name.clone());
        Ok(Some(name))
    }
}

/// The style that says the size of `made`, not fitted by another program: the drawing's own style `named` with that size, a style under the common one `named`, or one that says the size alone.
/// `of_styles_part` is whether the element that names it is in `styles.xml`.
fn made_style(styles: &[KeptStyle], track: &Track, (named, of_styles_part): (Option<&str>, bool), made: Made<'_>, prefix: &str) -> RawElement {
    match named.and_then(|name| kept_style(styles, track, name, of_styles_part)) {
        Some(("common", _)) => bare_style(track, made, named, prefix),
        Some((_, kept)) => {
            let mut style = RawElement::clone(&kept.element);
            let prefix = prefix_of(&style.name, prefix).to_owned();
            set_attribute(&mut style, "name", made.name, &prefix);
            set_size(track, &mut style, made.size, false, &prefix);
            style
        }
        None => bare_style(track, made, None, prefix),
    }
}

/// An automatic style of a track that says the size of `made`, under the common style `parent` when there is one: then another program is told not to fit the size, whatever that style says of it.
fn bare_style(track: &Track, made: Made<'_>, parent: Option<&str>, prefix: &str) -> RawElement {
    let mut attrs = RawAttrs::new();
    attrs.push(&format!("{prefix}:name"), made.name);
    attrs.push(&format!("{prefix}:family"), track.family);
    if let Some(parent) = parent {
        attrs.push(&format!("{prefix}:parent-style-name"), parent);
    }
    let mut style = RawElement { name: format!("{prefix}:style").into(), attrs, children: Vec::new() };
    set_size(track, &mut style, made.size, parent.is_some(), prefix);
    style
}

/// Gives the properties of `style` the size `size`; `fixed` says that another program is not to fit it, which a style that says it fits is told anyway.
fn set_size(track: &Track, style: &mut RawElement, size: i64, fixed: bool, prefix: &str) {
    let fixed = fixed || fitted(track, style);
    let found = style.children.iter().position(|node| matches!(node, RawNode::Element(child) if local_name(&child.name) == track.properties));
    let at = found.unwrap_or_else(|| {
        let properties = RawElement { name: format!("{prefix}:{}", track.properties).into(), attrs: RawAttrs::new(), children: Vec::new() };
        style.children.insert(0, RawNode::Element(properties));
        0
    });
    if let Some(RawNode::Element(properties)) = style.children.get_mut(at) {
        set_attribute(properties, track.size, &written(size), prefix);
        if fixed {
            set_attribute(properties, track.fitted, "false", prefix);
        }
    }
}

/// Whether the style says that another program fits the size of its tracks.
fn fitted(track: &Track, style: &RawElement) -> bool {
    properties(style, track).and_then(|properties| attribute(properties, track.fitted)) == Some("true")
}

/// The prefix of the qualified name `name`, or `other` for one with none.
pub(super) fn prefix_of<'a>(name: &'a str, other: &'a str) -> &'a str {
    name.split_once(':').map_or(other, |(prefix, _)| prefix)
}

/// Gives `element` the value `value` of its attribute `local`, under the prefix it has; one it lacks is added under `prefix`.
pub(super) fn set_attribute(element: &mut RawElement, local: &str, value: &str, prefix: &str) {
    let is_it = |name: &str| name.split_once(':').is_some_and(|(before, after)| before != "xmlns" && after == local);
    let held = element.attrs.iter().any(|(name, _)| is_it(name));
    let pairs = element.attrs.iter().map(|(name, old)| (name, if is_it(name) { value } else { old }));
    element.attrs = RawAttrs::from_pairs(pairs);
    if !held {
        element.attrs.push(&format!("{prefix}:{local}"), value);
    }
}
