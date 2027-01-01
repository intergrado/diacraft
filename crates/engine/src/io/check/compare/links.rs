//! The links in the text of a shape: how many of them the file lacks.
//!
//! **An `.odg` is asked for each link where the drawing has it**: in the same paragraph, on the same characters, with the same element. Both are told by the same reading of a text ([`links_of`]), so a
//! link whose words a person took out, or that a save said it has no place for, is not asked for, now or later. A `.diacraft` and a `.vsdx` hold the paragraphs of an `.odg` as they were read, with
//! their links (`runs`), and beside them the places that an edit gave those links: a file is asked for that list as it is.

use diacraft_doc::{ELEMENT_IDS, OdfLinks, RawElement, Shape, Text};
use diacraft_odg::{TextLink, link_of, links_of};

use super::super::class::Class;
use super::super::meter::Stop;
use super::style_names::declares;
use super::{Compare, text_bytes};

impl Compare<'_, '_> {
    /// Counts the links that the file lacks of the text of the shape in hand: `before` is the drawing's, and `after` the file's.
    pub(super) fn links_of_a_text(&mut self, before: &Shape, after: &Shape) -> Result<(), Stop> {
        let Some(wanted) = before.text.as_deref().filter(|text| holds_links(text)) else { return Ok(()) };
        let found = after.text.as_deref();
        let missing = if self.reads_odg() { self.links_not_there(wanted, found)? } else { self.places_not_kept(wanted, found)? };
        self.count(Class::Hyperlinks, u64::try_from(missing).unwrap_or(u64::MAX), || {
            format!("{missing} links of the text do not stand in the file where they do in the drawing")
        });
        Ok(())
    }

    /// How many of the links of the text `wanted` the text `found` does not have on the same characters. The two texts are charged before they are read.
    fn links_not_there(&mut self, wanted: &Text, found: Option<&Text>) -> Result<usize, Stop> {
        let size = |text: &Text| text_bytes(text).saturating_add(runs_of(text));
        self.step(size(wanted).saturating_add(found.map_or(0, size)))?;
        let mut steps = 0u64;
        let wanted = links_of(wanted, &mut steps);
        let found = found.map(|text| links_of(text, &mut steps)).unwrap_or_default();
        self.step(usize::try_from(steps).unwrap_or(usize::MAX))?;
        self.step(
            wanted
                .iter()
                .chain(&found)
                .fold(0usize, |sum, link| sum.saturating_add(link.element.attrs.len()).saturating_add(link.held.len()).saturating_add(1)),
        )?;
        // (Both are in the order they stand in, and none stands over another.)
        let place = |link: &TextLink| (link.at.paragraph, link.at.from, link.at.to);
        let mut found = found.iter().peekable();
        let mut missing = 0usize;
        for link in &wanted {
            while found.next_if(|other| place(other) < place(link)).is_some() {}
            let stands = found.peek().is_some_and(|other| {
                place(other) == place(link) && is_the_same(&other.element, &link.element) && !self.held_lost_text(&link.held, &other.held)
            });
            if !stands {
                missing = missing.saturating_add(1);
            }
        }
        Ok(missing)
    }

    /// How many places of links that the text `wanted` holds beside its paragraphs are not the file's: at least one where the two lists differ.
    fn places_not_kept(&mut self, wanted: &Text, found: Option<&Text>) -> Result<usize, Stop> {
        let (wanted, found) = (listed(wanted), found.and_then(listed));
        let places = |list: Option<&OdfLinks>| list.map_or(0, |list| list.places.len());
        self.step(places(wanted).saturating_add(places(found)))?;
        if wanted == found {
            return Ok(0);
        }
        let have = found.map_or(&[][..], |list| &list.places[..]);
        let lost = |list: &OdfLinks| list.places.iter().enumerate().filter(|(at, place)| have.get(*at) != Some(*place)).count();
        Ok(wanted.map_or(0, lost).max(1))
    }
}

fn listed(text: &Text) -> Option<&OdfLinks> {
    text.ext.get()?.odf.links.as_deref()
}

/// Whether two links are one: by the attributes of their elements, but for the names of the element, which the later parts of a link that was divided have none of, and the declarations of its prefixes,
/// which a save writes only where the place lacks them.
fn is_the_same(a: &RawElement, b: &RawElement) -> bool {
    let says = |(name, _): &(&str, &str)| !declares(name) && !ELEMENT_IDS.contains(name);
    a.attrs.iter().filter(says).eq(b.attrs.iter().filter(says))
}

/// Whether the markup beside a text holds a link.
fn holds_links(text: &Text) -> bool {
    text.ext.get().is_some_and(|data| data.odf.paragraphs.iter().flat_map(|paragraph| &paragraph.runs).any(|run| link_of(run).is_some()))
}

/// How many runs the markup beside a text holds, and paragraphs.
fn runs_of(text: &Text) -> usize {
    text.ext.get().map_or(0, |data| data.odf.paragraphs.iter().fold(0usize, |sum, p| sum.saturating_add(p.runs.len()).saturating_add(1)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/links/tests.rs"]
mod tests;
