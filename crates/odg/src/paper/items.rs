//! The scale of a drawing in its settings: the items `ScaleNumerator` and `ScaleDenominator` of the configuration, where LibreOffice keeps it.

use diacraft_container::xml::scan::{Tag, TagKind};
use diacraft_container::{Work, xml};

use super::attributes::Attributes;
use super::edits::Edits;
use super::held::Held;
use super::part::scanned;
use super::scale::Scale;
use super::scopes::{Scopes, text};
use crate::read::document::settings_scale::{self, MOST_NUMBER_BYTES};
use crate::read::values::names::Ns;
use crate::{Limits, OdgError};

/// The set of items that holds the two.
const SET: &str = "ooo:configuration-settings";

/// The items, the length on paper first.
const ITEMS: [&str; 2] = ["ScaleNumerator", "ScaleDenominator"];

/// The declarations of the elements that are put into a part.
const DECLARED: &str = r#"xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0" xmlns:ooo="http://openoffice.org/2004/office""#;

/// An item that the walk is in: which of the two, how deep it is, and where its content starts.
#[derive(Clone, Copy)]
struct OpenItem {
    at: usize,
    depth: usize,
    start: usize,
}

/// An item that is held: where its content is, and the number it is, if it is one. **The number is found once**, when the item is noted: what follows asks for it here, and reads no text again.
#[derive(Clone, Copy, Debug)]
struct Noted {
    content: (usize, usize),
    number: Option<f64>,
}

/// Where a part says the scale, and where it may.
#[derive(Debug, Default)]
struct Found {
    /// Each item: the first of its name that is a number, as the read takes it, or else the first of its name.
    items: [Option<Noted>; 2],
    /// The set of items, with the prefix of its attributes.
    set: Option<(Held, String)>,
    settings: Option<Held>,
    meta: Option<Held>,
    root: Option<Held>,
}

impl Found {
    /// Looks through `part`.
    fn of(part: &[u8], limits: &Limits, work: &mut Work) -> Result<Found, OdgError> {
        let mut found = Found::default();
        let (mut scopes, mut attrs) = (Scopes::default(), Attributes::new(&limits.container.xml));
        let mut parsed = Work::default();
        // The elements the walk is in that matter: the set, with whether it is the first, and the item in it, each with its depth. In a flat drawing the sets of the first settings count alone:
        // a drawing in the drawing has settings of its own.
        let (mut set, mut item): (Option<(usize, bool)>, Option<OpenItem>) = (None, None);
        let (mut flat, mut in_settings) = (false, false);
        let walked = scanned("settings.xml", part, limits, work, |tag| {
            if tag.kind == TagKind::Close {
                if let Some(open) = item
                    && tag.depth == open.depth
                {
                    found.item(part, open.at, (open.start, tag.start), limits, &mut parsed);
                    item = None;
                }
                found.closes(tag, set.filter(|(_, first)| *first).map(|(depth, _)| depth));
                set = set.filter(|(depth, _)| *depth != tag.depth);
                in_settings &= tag.depth != 1;
                return Ok(());
            }
            if !attrs.enter(part, tag)? {
                return Ok(());
            }
            let attrs = &attrs.of_tag;
            scopes.enter(part, tag.depth, attrs);
            let held = || Held { name: tag.name.to_owned(), start_end: tag.end, empty: tag.kind == TagKind::Empty, end: tag.end, close: tag.end };
            let named = scopes.value(part, attrs, (Ns::Config, "name"));
            let open = tag.kind == TagKind::Open;
            match scopes.element(tag.name) {
                (_, local) if tag.depth == 0 => (found.root, flat) = (Some(held()), local == "document"),
                (Ns::Office, "meta") if tag.depth == 1 => found.meta = Some(held()),
                (Ns::Office, "settings") if tag.depth == 1 && found.settings.is_none() => (found.settings, in_settings) = (Some(held()), open),
                (Ns::Config, "config-item-set") if named == Some(SET) && set.is_none() && (in_settings || !flat) => {
                    let first = found.set.is_none();
                    if first {
                        let prefix = attrs.iter().map(|attr| text(part, attr.name)).find(|name| scopes.attribute(name) == (Ns::Config, "name"));
                        found.set = Some((held(), prefix.and_then(|name| name.strip_suffix("name")).unwrap_or_default().to_owned()));
                    }
                    set = open.then_some((tag.depth, first));
                }
                (Ns::Config, "config-item") if set.is_some() && item.is_none() && open => {
                    let at = ITEMS.iter().position(|name| named == Some(name));
                    item = at.map(|at| OpenItem { at, depth: tag.depth, start: tag.end });
                }
                _ => {}
            }
            Ok(())
        });
        work.xml_events = work.xml_events.saturating_add(parsed.xml_events);
        walked?;
        Ok(found)
    }

    /// Notes the content of an item, that at `at` of the two. Nothing after an item that is a number is read. `work` counts the parse of a content that has markup.
    fn item(&mut self, part: &[u8], at: usize, content: (usize, usize), limits: &Limits, work: &mut Work) {
        let Some(place) = self.items.get_mut(at).filter(|place| place.and_then(|held| held.number).is_none()) else { return };
        let noted = Noted { content, number: number(part, content, limits, work) };
        if place.is_none() || noted.number.is_some() {
            *place = Some(noted);
        }
    }

    /// Notes where an element that is held ends.
    fn closes(&mut self, tag: &Tag<'_>, set: Option<usize>) {
        let held = match tag.depth {
            0 => self.root.as_mut(),
            depth if set == Some(depth) => self.set.as_mut().map(|(held, _)| held),
            1 => {
                [self.meta.as_mut(), self.settings.as_mut()].into_iter().flatten().find(|held| held.close == held.start_end && held.name == tag.name)
            }
            _ => None,
        };
        if let Some(held) = held {
            (held.close, held.end) = (tag.start, tag.end);
        }
    }

    /// Puts `items` into the set, or into a set put into the settings, or into settings put into the part.
    fn put(&self, items: impl Fn(&str) -> String, edits: &mut Edits) {
        if let Some((set, prefix)) = &self.set {
            return set.put_last(items(prefix), edits);
        }
        let set = format!(r#"<config:config-item-set {DECLARED} config:name="{SET}">{}</config:config-item-set>"#, items("config:"));
        if let Some(settings) = &self.settings {
            return settings.put_last(set, edits);
        }
        let Some(root) = &self.root else { return };
        let office = root.prefix();
        let settings = format!("<{office}settings>{set}</{office}settings>");
        // In a flat drawing the settings stand after the metadata (the schema's order), and before the rest.
        match &self.meta {
            Some(meta) => edits.put((meta.end, meta.end), settings),
            None if root.empty || root.name.ends_with("document-settings") => root.put_last(settings, edits),
            None => edits.put((root.start_end, root.start_end), settings),
        }
    }
}

/// The scale `part` says, a `settings.xml` or a flat drawing: `None` for 1 to 1, for no scale, and for one that is not two numbers above 0, of which the read tells.
pub(super) fn scale_in(part: &[u8], limits: &Limits, work: &mut Work) -> Option<Scale> {
    let [paper, drawing] = Found::of(part, limits, work).ok()?.items.map(|item| item?.number.filter(|n| *n > 0.0));
    Scale::of(paper?, drawing?)
}

/// The scale that `part`, the `settings.xml` of a package, says, by the read's own walk of it.
pub(super) fn scale_of_settings(part: &[u8], limits: &Limits) -> Option<Scale> {
    let (paper, drawing) = settings_scale::scale_of(&xml::parse_with(part, &limits.container.xml).ok()?)?;
    Scale::of(paper, drawing)
}

/// The number that the content of an item is, as the read takes it: the text without the markup and the references in it, its line ends made one byte each.
fn number(part: &[u8], content: (usize, usize), limits: &Limits, work: &mut Work) -> Option<f64> {
    let raw = text(part, content);
    // More bytes than a number may have, with no markup, reference or carriage return among them: the read's text is no shorter, so it is none, and no more of it is looked at.
    let plain_too_long = raw.as_bytes().get(..=MOST_NUMBER_BYTES).is_some_and(|start| !start.iter().any(|byte| matches!(byte, b'<' | b'&' | b'\r')));
    crate::test_support::scale_reads::note(if plain_too_long { MOST_NUMBER_BYTES + 1 } else { raw.len() });
    if plain_too_long {
        return None;
    }
    if !raw.contains(['<', '&', '\r']) {
        return settings_scale::number_of(raw);
    }
    settings_scale::number_of(&xml::parse_counted(format!("<i>{raw}</i>").as_bytes(), &limits.container.xml, work).ok()?.text())
}

/// `part` saying `scale`, or 1 to 1 for none where it says a scale. `None` when that changes nothing.
pub(super) fn saying(part: &[u8], scale: Option<Scale>, limits: &Limits, work: &mut Work) -> Result<Option<Vec<u8>>, OdgError> {
    let found = Found::of(part, limits, work)?;
    if scale.is_none() && found.items.iter().any(Option::is_none) {
        return Ok(None);
    }
    let numbers = scale.map_or([1, 1], |scale| [scale.paper, scale.drawing]);
    let mut edits = Edits::of(part, limits);
    for (item, number) in found.items.iter().zip(numbers) {
        if let Some(place) = item.map(|item| item.content).filter(|place| text(part, *place) != number.to_string()) {
            edits.put(place, number.to_string());
        }
    }
    if found.items.iter().any(Option::is_none) {
        let item = |prefix: &str, (name, number): (&str, u32)| {
            format!(r#"<{prefix}config-item {prefix}name="{name}" {prefix}type="int">{number}</{prefix}config-item>"#)
        };
        let missing: Vec<(&str, u32)> =
            ITEMS.into_iter().zip(numbers).zip(&found.items).filter(|(_, place)| place.is_none()).map(|(item, _)| item).collect();
        found.put(|prefix| missing.iter().map(|one| item(prefix, *one)).collect(), &mut edits);
    }
    edits.apply(part)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/paper/items/tests.rs"]
mod tests;
