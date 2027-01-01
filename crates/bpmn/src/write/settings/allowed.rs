//! What of an entry may stand in a file at all.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::{El, Node, first_bad_char, write_element};

use super::Holders;
use super::sound::{escaped_bytes, is_sound, is_value, may_declare, qualified};
use super::used::Used;
use super::words::before_colons;
use crate::bpsim::is_simulation;
use crate::limits::{ITEM_BYTES, KeepLimits};
use crate::model::{Measure, Part, measure};
use crate::names::{Colored, Holder, Names, declared, is_foreign};

/// What of one part of an entry may stand in a file, whatever element it goes to. It is found once for each part, however many shapes hold it, so that a bad one costs the same for one shape as
/// for thousands.
#[derive(Default)]
pub(super) struct Allowed<'a> {
    pub(super) attributes: Vec<Attribute<'a>>,
    /// The elements and the comments beside them, each with what it costs to look at it. Without an element there are no comments either.
    pub(super) content: Vec<(usize, Item<'a>)>,
    /// Whether an attribute, and whether anything of the content, is not among them. Blanks between the elements are nothing.
    pub(super) lacks_attribute: bool,
    pub(super) lacks_content: bool,
    /// Whether an element or a comment is past the limits of one setting, so that nobody may walk through the part.
    pub(super) is_past: bool,
}

/// An attribute that is a setting.
pub(super) struct Attribute<'a> {
    pub(super) space: &'a str,
    pub(super) prefix: &'a str,
    pub(super) local: &'a str,
    pub(super) value: &'a str,
    /// The prefixes that its value holds, with what they stand for.
    pub(super) needs: Vec<(&'a str, &'a str)>,
    /// How many bytes the value takes in the file.
    pub(super) bytes: usize,
    pub(super) size: Measure,
    /// What it costs to look at it.
    pub(super) cost: usize,
}

/// What stands in an extension element.
pub(super) enum Item<'a> {
    Setting(Setting<'a>),
    Comment {
        text: &'a str,
        size: Measure,
    },
    /// A comment that XML does not allow or that is too long. It is told of when a setting stands beside it.
    BadComment,
}

/// An element that is a setting.
pub(super) struct Setting<'a> {
    pub(super) space: &'a str,
    pub(super) el: &'a El,
    /// The prefixes that it needs from round it, with what they stand for, in the order of their first use.
    pub(super) needs: Vec<(&'a str, &'a str)>,
    /// Whether a name in it is in no namespace because nothing is declared for it.
    pub(super) needs_none: bool,
    pub(super) size: Measure,
}

impl<'a> Allowed<'a> {
    /// What is allowed of each part that `holders` have, by the part.
    pub(super) fn of_all(holders: &Holders<'a>, limits: &KeepLimits) -> HashMap<*const Part, Allowed<'a>> {
        let mut found: HashMap<*const Part, Allowed<'a>> = HashMap::new();
        for part in holders.parts() {
            found.entry(std::ptr::from_ref(part)).or_insert_with(|| Allowed::of(part, limits));
        }
        found
    }

    fn of(part: &'a Part, limits: &KeepLimits) -> Allowed<'a> {
        let mut allowed = Allowed::default();
        allowed.add_attributes(&part.attributes, limits);
        for node in &part.content {
            allowed.add(node, limits);
        }
        // Nor may anybody walk through details that are past them.
        allowed.is_past |= part.details.iter().flat_map(|details| &details.children).any(|node| measure(node, limits).is_err());
        if !allowed.content.iter().any(|(_, item)| matches!(item, Item::Setting(_))) {
            allowed.content.clear();
        }
        allowed
    }

    fn add_attributes(&mut self, attributes: &'a [(String, String)], limits: &KeepLimits) {
        let mut names = Names::default();
        names.declare(attributes);
        // No element has two attributes of one name in one namespace.
        let mut met: HashSet<(&str, &str)> = HashSet::new();
        for (name, value) in attributes.iter().filter(|(name, _)| declared(name).is_none()) {
            match attribute(name, value, &mut names, limits).filter(|one| met.insert((one.space, one.local))) {
                Some(one) => self.attributes.push(one),
                None => self.lacks_attribute = true,
            }
        }
    }

    fn add(&mut self, node: &'a Node, limits: &KeepLimits) {
        let size = measure(node, limits).ok();
        match node {
            Node::El(el) => match size.and_then(|size| setting(el, size)) {
                Some(setting) => self.content.push((cost(setting.size, declared_bytes(el)), Item::Setting(setting))),
                None => self.lacks_content = true,
            },
            Node::Comment(text) => {
                let is_sound = !text.contains("--") && !text.ends_with('-') && first_bad_char(text).is_none();
                let item = size.filter(|_| is_sound).map_or(Item::BadComment, |size| Item::Comment { text, size });
                self.content.push((cost(size.unwrap_or_default(), 0), item));
            }
            Node::Text(text) | Node::CData(text) => self.lacks_content |= !text.trim().is_empty(),
            Node::Pi { .. } => self.lacks_content = true,
        }
        self.is_past |= size.is_none();
    }
}

/// The attribute `name` of an entry, when it is another program's and may stand in a file. `names` holds the declarations it came with.
fn attribute<'a>(name: &'a str, value: &'a str, names: &mut Names<'a>, limits: &KeepLimits) -> Option<Attribute<'a>> {
    // One without a prefix is the element's own.
    let (space, _) = names.expand(name, true).filter(|(space, _)| !space.is_empty())?;
    let (prefix, local) = qualified(name)?;
    // Which colors are DiaCraft's own depends on the element.
    if !is_foreign(space, Holder::Attribute { on: Colored::Nothing, name: local, value }) || !may_declare(prefix, space) {
        return None;
    }
    let size = Measure::of_attribute(name, value, limits).ok()?;
    if !is_value(value) {
        return None;
    }
    let need = |word| names.binding(word).filter(|uri| may_declare(word, uri)).map(|uri| (word, uri));
    let needs = before_colons(value).filter_map(need).collect();
    Some(Attribute { space, prefix, local, value, needs, bytes: escaped_bytes(value), size, cost: cost(size, 0) })
}

/// The element `el` of an entry, when it is another program's and may stand in a file. It is as large as `size` says.
fn setting(el: &El, size: Measure) -> Option<Setting<'_>> {
    let mut names = Names::default();
    // The writing tests the characters of the texts, the comments and the instructions.
    if !is_sound(el, &mut names) || write_element(&mut Vec::new(), el).is_err() {
        return None;
    }
    names.enter(el);
    let (space, _) = names.expand(&el.name, false)?;
    // The simulation of a drawing is written from the drawing alone.
    if !is_foreign(space, Holder::Element) || is_simulation(space) {
        return None;
    }
    let used = Used::of(el);
    let needs_none = used.contains(&"") && names.binding("").is_none();
    let need = |prefix| names.binding(prefix).map(|uri| (prefix, uri));
    let needs = used.into_iter().filter(|prefix| !prefix.is_empty()).filter_map(need).collect();
    Some(Setting { space, el, needs, needs_none, size })
}

/// How many bytes the declarations in `el` have, which is no deeper than a setting may be.
pub(in crate::write) fn declared_bytes(el: &El) -> usize {
    let own = el.attrs.iter().filter(|(name, _)| declared(name).is_some()).map(|(name, uri)| name.len().saturating_add(uri.len()));
    own.chain(el.elements().map(declared_bytes)).fold(0, usize::saturating_add)
}

/// What it costs to look at something of the size `size` with `declared` bytes of declarations, in bytes. The least of it costs something too.
pub(in crate::write) fn cost(size: Measure, declared: usize) -> usize {
    size.items.max(1).saturating_mul(ITEM_BYTES).saturating_add(size.bytes).saturating_add(declared)
}
