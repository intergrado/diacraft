//! The phases of a text's comparison.

mod runs;

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::{
    ELEMENT_IDS, ExtData, HeldStyleValue, Kept, OdfListLevel, OdfParagraph, OdfRun, OdfText, OdfTextStyle, RawElement, RawNode, Shape, Text,
    count_read_here,
};
use diacraft_odg::is_date_time_read_whole;
use diacraft_odg::write::{StandingParagraph, standing_text};

use super::super::class::Class;
use super::super::kept;
use super::super::meter::Stop;
use super::stretches::split;
use super::style_names::{declares, is_same};
use super::{Compare, cut, shows_picture, sized_in_text, text_bytes};

/// What the file is asked of one paragraph of the markup beside a text.
struct Asked<'a> {
    /// The paragraph of the file that it is asked of, by its place.
    at: usize,
    /// The held values of its style.
    style: Cow<'a, [HeldStyleValue]>,
    /// Its runs, each with the held values of its style that are asked for.
    runs: Cow<'a, [OdfRun]>,
    /// The person changed its letters, so that no run of it lies where it lay.
    changed: bool,
    /// The text has it no more, so that nothing is asked of the lists it was in, or of its element.
    gone: bool,
}

/// The nodes of a text held where they stand, each with the cost of comparing it.
type ElementCosts<'a> = Vec<(&'a RawNode, usize)>;

impl Compare<'_, '_> {
    /// The characters are copied once for each side to be told paragraph by paragraph: a step for each sixty-four bytes, charged before they are.
    pub(super) fn text_paragraphs(&mut self, before: &Text, after: Option<&Text>) -> Result<(), Stop> {
        self.step(text_bytes(before).saturating_add(after.map_or(0, text_bytes)) >> 6)?;
        let mut differing = 0usize;
        let mut first: Option<usize> = None;
        let wanted = split(before);
        let found = after.map(split).unwrap_or_default();
        for (at, paragraph) in wanted.iter().enumerate() {
            if found.get(at).map(|p| &p.characters) != Some(&paragraph.characters) {
                differing += 1;
                first.get_or_insert(at);
            }
        }
        self.count(Class::Text, u64::try_from(differing).unwrap_or(u64::MAX), || {
            let at = first.unwrap_or(0);
            let of = |list: &[super::stretches::Paragraph]| list.get(at).map(|p| cut(&p.characters));
            format!("the paragraph {at} {:?} is {:?} in the file", of(&wanted), of(&found))
        });
        Ok(())
    }

    /// The formatting that the paragraphs and runs of the text of `shape` held, and what the text kept beside its characters, against the file's text `after`. → the classes (bits) that differ.
    pub(super) fn held_formatting(&mut self, shape: &Shape, after: Option<&Text>, moved: Option<&Kept>) -> Result<u32, Stop> {
        let Some((before, held)) = shape.text.as_deref().and_then(|text| Some((text, text.ext.get()?))) else { return Ok(0) };
        let mut flags = 0;
        let have = after.and_then(|t| t.ext.get()).map_or(&[][..], |found| found.odf.paragraphs.as_slice());
        let held_paragraphs = &held.odf.paragraphs;
        // The formatting a shape a save into the file rewrote held is the file's earlier text ([`Splice`](super::Splice)): it is not asked for. (An `.odg` is asked for its links apart: `links`.)
        let earlier = self.rewritten_here || self.new_here;
        let (wanted, count) = (kept::paragraphs_asked(held_paragraphs.len(), before), have.len());
        if !earlier && wanted > count {
            flags |= self.flag(Class::TextFormatting, || format!("the text held the formatting of {wanted} paragraphs, and the file's of {count}"));
        }
        let standing = if earlier { None } else { self.standing(shape, before)? };
        for (at, wanted) in held_paragraphs.iter().enumerate() {
            let asked = asked_of(at, wanted, standing.as_ref().and_then(|standing| standing.get(at)).map(Option::as_ref));
            let Some(found) = have.get(asked.at) else { continue };
            let mut why: Option<&'static str> = None;
            let style = if self.model_file { without_what_no_style_says(asked.style, found) } else { asked.style };
            if !earlier && self.held_lost_text(&style, &found.style.held) {
                why = Some("a held value of its style");
            }
            // The runs, by the characters they cover and not by where one ends and the next begins: the writer joins neighbouring runs of one style.
            let there = if asked.changed { without_plain_fields(&found.runs) } else { Cow::Borrowed(&found.runs[..]) };
            let runs = self.runs_differ(&asked.runs, &there)?;
            if let Some(runs) = runs.why.filter(|_| !earlier) {
                why = Some(runs);
            }
            self.count(Class::Hyperlinks, runs.links, || format!("{} links of the paragraph {at} are not in the file's", runs.links));
            if !earlier && !asked.gone && levels_differ(&wanted.levels, &found.levels) {
                why = Some("its list levels");
            }
            if !earlier && !asked.gone && wanted.element != found.element && wanted.element.is_some() {
                why = Some("its element");
            }
            if let Some(why) = why {
                flags |= self.flag(Class::TextFormatting, || format!("the paragraph {at} differs in {why}"));
            }
        }
        if !earlier {
            self.beside_the_characters(held, after.and_then(|t| t.ext.get()), moved);
        }
        Ok(flags)
    }

    /// What stands of the markup beside the text `before` of `shape`, for a file that a save from the model made ([`Compare::model_file`](super::Compare)): **that save writes the style of a paragraph
    /// or a run as the file it came from had it while the letters and their row are as they were read, and from the cells when the person changed them**. The markup then says what an earlier file said,
    /// and the file is asked for the cells alone, which are compared letter by letter ([`Compare::rows_of_characters`]). `None` for any other file, which is asked for all of it. Charged before the walk.
    fn standing(&mut self, shape: &Shape, before: &Text) -> Result<Option<Vec<Option<StandingParagraph>>>, Stop> {
        if !self.model_file {
            return Ok(None);
        }
        self.step((text_bytes(before) >> 6).saturating_add(before.parts.len()))?;
        let mut steps = 0;
        let standing = standing_text(shape, &mut steps);
        self.step(usize::try_from(steps).unwrap_or(usize::MAX))?;
        Ok(standing)
    }

    /// What a text keeps beside its characters: the attributes of the element that held it and what stood there among its paragraphs, and what a newer `.diacraft` said of it. Each is asked for
    /// in the file's text, and, of a text box written as a custom shape, in `moved` too: what the file's shape holds of the box ([`kept::box_on_the_shape`]).
    pub(super) fn beside_the_characters(&mut self, before: &ExtData<OdfText>, after: Option<&ExtData<OdfText>>, moved: Option<&Kept>) {
        let none = Kept::default();
        let text = after.map_or(&none, |found| &found.odf.kept);
        let joined = moved.map(|moved| kept::joined(text, moved));
        let same = self.kept_kept(&before.native, after.map_or(&none, |found| &found.native))
            && self.kept_kept(&before.odf.kept, joined.as_ref().unwrap_or(text));
        if !same {
            self.count(Class::KeptData, 1, || "what the text kept beside its characters".to_owned());
        }
    }

    /// **What a text holds whole where it stands** (a mark, a drawing object anchored as a character): each of the drawing's is in the file's text, in order. One that is not is
    /// told as a picture when it shows one (a frame of a `draw:image`), and as kept data otherwise. Charged before the walk: a step for each part of both texts.
    pub(super) fn text_elements(&mut self, before: &Text, after: Option<&Text>) -> Result<(), Stop> {
        self.step(before.parts.len().saturating_add(after.map_or(0, |t| t.parts.len())))?;
        let (wanted_list, found) = self.text_element_costs(before, after)?;
        self.match_text_elements(wanted_list, found)
    }

    /// Each node with what a comparison of it walks (its nodes, attributes and bytes, [`super::node_cost`]), found once: a walk of each tree, charged as the walk of the text's parts is.
    fn text_element_costs<'a>(&mut self, before: &'a Text, after: Option<&'a Text>) -> Result<(ElementCosts<'a>, ElementCosts<'a>), Stop> {
        let found = after.map(sized_in_text).unwrap_or_default();
        let wanted_list = sized_in_text(before);
        let walked = found.iter().chain(wanted_list.iter()).map(|(_, cost)| *cost).fold(0usize, usize::saturating_add);
        self.step(walked)?;
        Ok((wanted_list, found))
    }

    /// The file's are looked through from the one after the last found, and **each comparison is charged by the smaller of the two trees before it is made** (a comparison of two trees walks
    /// them to where they differ, at most the smaller): a text of many large ones that are not there stops the walk, in words, rather than scan without end.
    fn match_text_elements(&mut self, wanted_list: ElementCosts<'_>, found: ElementCosts<'_>) -> Result<(), Stop> {
        let mut next = 0usize;
        for (wanted, cost) in wanted_list {
            let mut at = next;
            let mut hit = None;
            while let Some((have, have_cost)) = found.get(at) {
                self.step(cost.min(*have_cost).max(1))?;
                if is_held(have, wanted, self.new_here) {
                    hit = Some(at);
                    break;
                }
                at += 1;
            }
            match hit {
                Some(at) => next = at.saturating_add(1),
                None => {
                    let class = if shows_picture(wanted) { Class::Pictures } else { Class::KeptData };
                    self.count(class, 1, || {
                        "an element the text held where it stands (a mark, or an object anchored as a character) is not in the file's text".to_owned()
                    });
                }
            }
        }
        Ok(())
    }
}

/// What the file is asked of the paragraph `wanted` of the markup, the one at `at`. `standing` says what stands of it: `None` where that is not told, and then all of it is asked for. Of one whose
/// letters were changed, the links, the lists and the element are asked for, and what its style says of the paragraph; and `Some(None)` is one that the person took out.
fn asked_of<'a>(at: usize, wanted: &'a OdfParagraph, standing: Option<Option<&StandingParagraph>>) -> Asked<'a> {
    let Some(stands) = standing else {
        return Asked { at, style: Cow::Borrowed(&wanted.style.held[..]), runs: Cow::Borrowed(&wanted.runs[..]), changed: false, gone: false };
    };
    let bare = |run: &OdfRun| OdfRun { style: OdfTextStyle { held: Vec::new(), ..run.style.clone() }, ..run.clone() };
    let run_stands = |place: usize| stands.is_some_and(|stands| stands.runs.get(place).copied().unwrap_or(false));
    let changed = |(place, run): (usize, &OdfRun)| !run.style.held.is_empty() && !run_stands(place);
    let letters_changed = stands.is_none_or(|stands| !stands.letters);
    let runs = if letters_changed {
        Cow::Owned(without_plain_fields(&wanted.runs).iter().map(bare).collect())
    } else if wanted.runs.iter().enumerate().any(changed) {
        Cow::Owned(wanted.runs.iter().enumerate().map(|(place, run)| if run_stands(place) { run.clone() } else { bare(run) }).collect())
    } else {
        Cow::Borrowed(&wanted.runs[..])
    };
    let style = match stands {
        Some(stands) if stands.style && stands.own_text => Cow::Borrowed(&wanted.style.held[..]),
        // (Its letters under no span are on another row now: they have a span of their own, and the values of the paragraph alone stand.)
        Some(stands) if stands.style => Cow::Owned(wanted.style.held.iter().filter(|value| value.group.is_paragraph()).cloned().collect()),
        _ => Cow::Borrowed(&[][..]),
    };
    Asked { at: stands.map_or(at, |stands| stands.at), style, runs, changed: letters_changed, gone: stands.is_none() }
}

/// `runs` without the page numbers, page counts and the other fields whose element says no more than the field of the text does ([`is_plain_field`]): the text holds each as a field, and the fields are
/// compared apart, by their number and their rows. One that says more in an attribute, or that the text has no field for, stays.
fn without_plain_fields(runs: &[OdfRun]) -> Cow<'_, [OdfRun]> {
    let is_plain = |run: &OdfRun| run.element.as_deref().is_some_and(is_plain_field);
    if !runs.iter().any(is_plain) {
        return Cow::Borrowed(runs);
    }
    Cow::Owned(runs.iter().filter(|run| !is_plain(run)).cloned().collect())
}

/// Whether `element` is a field of which its row in the text holds everything: a page number, a page count or a file name with no attribute, or a date or a time that states its value alone, whole
/// ([`is_date_time_read_whole`]). The save spells such a value as the row holds it (`2026-03-04T00:00:00` for `2026-03-04`), and the row's value is compared.
fn is_plain_field(element: &RawElement) -> bool {
    let is_plain = |child: &RawNode| matches!(child, RawNode::Text(_)) || count_read_here(child).is_some();
    let (prefix, local) = element.name.split_once(':').unwrap_or(("", &element.name));
    // The value of a date or a time, where it is all that the element says.
    let states_its_value = |of: &str, time: bool| {
        let mut attrs = element.attrs.iter();
        let stated = attrs.next().filter(|(name, _)| name.split_once(':') == Some((prefix, of)));
        attrs.next().is_none() && stated.is_some_and(|(_, value)| is_date_time_read_whole(value, time))
    };
    let says_no_more = match local {
        "page-number" | "page-count" | "file-name" => element.attrs.is_empty(),
        "date" => states_its_value("date-value", false),
        "time" => states_its_value("time-value", true),
        _ => false,
    };
    says_no_more && element.children.iter().all(is_plain)
}

/// The held values `style` of a paragraph that the file's paragraph `found` is asked for. **A value with no attribute says that the paragraph's style stated none of its group**, which a paragraph that names
/// no style says too: the writer makes no style where it would hold nothing.
fn without_what_no_style_says<'a>(style: Cow<'a, [HeldStyleValue]>, found: &OdfParagraph) -> Cow<'a, [HeldStyleValue]> {
    let says_none = |value: &HeldStyleValue| value.attrs.is_empty() && value.kept.is_empty();
    if found.style.name.is_some() || !style.iter().any(says_none) {
        return style;
    }
    Cow::Owned(style.iter().filter(|value| !says_none(value)).cloned().collect())
}

/// Whether the lists round a paragraph are not the drawing's in the file: another number of them, or one whose element lacks what the drawing's holds beside its paragraphs. (How many paragraphs stood
/// between two such children is the text's own to say.)
fn levels_differ(wanted: &[OdfListLevel], found: &[OdfListLevel]) -> bool {
    fn beside(shell: Option<&Arc<RawElement>>) -> impl Iterator<Item = &RawNode> {
        shell.into_iter().flat_map(|shell| shell.children.iter()).filter(|node| count_read_here(node).is_none())
    }
    let lost =
        |wanted: Option<&Arc<RawElement>>, found: Option<&Arc<RawElement>>| beside(wanted).next().is_some() && !beside(wanted).eq(beside(found));
    wanted.len() != found.len()
        || wanted.iter().zip(found).any(|(w, f)| lost(w.list.as_ref(), f.list.as_ref()) || lost(w.item.as_ref(), f.item.as_ref()))
}

/// Whether the node `have` of the file's text is the node `wanted` of the drawing's, the namespaces that it declares aside. In a shape that is new to the file (`added`) an element has no name of its
/// own, which the shape it was copied from has.
fn is_held(have: &RawNode, wanted: &RawNode, added: bool) -> bool {
    if is_same(have, wanted) {
        return true;
    }
    let (RawNode::Element(have), RawNode::Element(wanted)) = (have, wanted) else { return false };
    let says = |(name, _): &(&str, &str)| !declares(name) && !ELEMENT_IDS.contains(name);
    added && have.name == wanted.name && have.attrs.iter().filter(says).eq(wanted.attrs.iter().filter(says)) && have.children == wanted.children
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/text/tests.rs"]
mod tests;
