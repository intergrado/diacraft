//! What an edit in place of a paragraph is told of the links of its text (`text:a`), and whether it leaves each of them where it is to be.

use super::super::runs::Step;
use super::super::zero::links::{LinkPlace, PlacedLink, place_links};
use super::followed_links::FollowedLinks;
use super::in_place_edit::Span;
use super::links::{link_round, stays_in_place};
use super::{TextEdit, Token};

/// What an edit in place is told of the links of the text.
pub(super) enum InPlaceLinks<'e> {
    /// Where the drawing has them, with the numbers of the paragraph in the file and in the model.
    Followed(&'e FollowedLinks, (usize, usize)),
    /// The drawing does not tell: the characters of the paragraphs that are put in right after the one edited, where a line break that divides a link puts its second part.
    Put(Vec<&'e str>),
}

impl<'e> InPlaceLinks<'e> {
    /// Of the paragraph `old` of the file, which the step `k` of `edit` makes the paragraph `new` of the model. `steps` counts the characters that are looked at.
    pub(super) fn of(edit: &'e TextEdit, k: usize, (old, new): (usize, usize), steps: &mut u64) -> InPlaceLinks<'e> {
        if let Some(links) = edit.links.as_ref() {
            return InPlaceLinks::Followed(links, (old, new));
        }
        let put = |step: &Step| if let Step::Insert { new } = *step { edit.new.get(new).map(|view| view.chars.as_str()) } else { None };
        let after: Vec<&str> = edit.steps.get(k.saturating_add(1)..).unwrap_or_default().iter().map_while(put).collect();
        *steps = steps.saturating_add(after.iter().map(|chars| chars.len() as u64).sum());
        InPlaceLinks::Put(after)
    }

    /// Whether the edit `span` of the characters of the text at `token`, made where they stand, leaves each link of the paragraph where it is to be, `old` and `new` being the paragraph's characters.
    pub(super) fn stay(&self, tokens: &[Token], token: usize, span: &Span, chars: (&str, &str)) -> bool {
        match self {
            InPlaceLinks::Followed(links, paragraph) => links.stay_in_place(*paragraph, link_round(tokens, token), span),
            InPlaceLinks::Put(after) => stays_in_place(tokens, token, span, chars) && !divides(tokens, token, chars, after),
        }
    }
}

/// Whether the placing rule puts a part of the link round the text at `token` in one of the paragraphs `after`, which are put in right after this one: a line break divides it, and its other part needs
/// the tags of this paragraph, which is then written whole.
fn divides(tokens: &[Token], token: usize, (old, new): (&str, &str), after: &[&str]) -> bool {
    let Some((from, to)) = link_round(tokens, token).filter(|_| !after.is_empty()) else { return false };
    let new: Vec<&str> = std::iter::once(new).chain(after.iter().copied()).collect();
    let in_one_after = |placed: &PlacedLink| matches!(placed, PlacedLink::At(parts) if parts.iter().any(|part| part.paragraph > 0));
    // (A rule that cannot be asked leaves the paragraph to be written whole, where it is asked again.)
    place_links(&[old], &new, &[LinkPlace { paragraph: 0, from, to }], &mut 0).map_or(true, |placed| placed.iter().any(in_one_after))
}
