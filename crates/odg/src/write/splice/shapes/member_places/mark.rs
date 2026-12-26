//! What the save puts in DiaCraft's data of a shape once the file it made was read.

use super::super::super::super::markup::scan::Scopes;
use super::super::super::super::{Limits, WriteError, WriteWork};
use super::super::super::Splicer;
use super::super::super::attrs::TagEdit;
use crate::ext::fingerprint::{Fp, Key};
use crate::ext::member_positions::{ATTR, Positions};
use crate::ext::names::TEXT_BLOCK;
use crate::read::values::names::Ns;

/// The records that a style is given: where the markup puts the member of a group that names it, and the fingerprint of the formatting that the markup gives the shape's words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Mark {
    pub places: Option<Positions>,
    pub words: Option<Fp>,
}

impl Mark {
    /// How many attributes there are.
    pub fn len(&self) -> u64 {
        u64::from(self.places.is_some()).saturating_add(u64::from(self.words.is_some()))
    }

    /// What two equal marks have alike, and no other two.
    pub fn key(&self) -> String {
        format!("{} {}", self.places.map(|places| places.text()).unwrap_or_default(), self.words.map(|words| words.text()).unwrap_or_default())
    }

    /// Sets the records on the tag at `props` of `bytes`, the file's own or that of a copy: the place in place of the one it has or behind all, and the fingerprint, which the tag has not, **where a save
    /// that knew it would have written it** ([`follows_the_words`]).
    pub fn put(
        &self,
        (bytes, props, scope): (&[u8], (usize, usize), u32),
        scopes: &mut Scopes,
        splice: &mut Splicer<'_>,
        limits: &Limits,
        work: &mut WriteWork,
    ) -> Result<(), WriteError> {
        let mut tag = TagEdit::new(bytes, props, scope, work)?;
        if let Some(words) = self.words {
            work.charge_attribute(limits)?;
            let (format, held) = (Key::Format.attr(), tag.in_namespace(scopes, Ns::Diacraft, work));
            match held.iter().find(|(_, local)| follows_the_words(local)) {
                Some((at, _)) => tag.add_before(splice, *at, &format, &words.text())?,
                None => tag.add(splice, scopes, work, Ns::Diacraft, &format, &words.text())?,
            }
        }
        if let Some(places) = self.places {
            work.charge_attribute(limits)?;
            match tag.find(scopes, Ns::Diacraft, ATTR, work) {
                Some(at) => tag.set(splice, at, &places.text())?,
                None => tag.add(splice, scopes, work, Ns::Diacraft, ATTR, &places.text())?,
            }
        }
        Ok(())
    }
}

/// Whether the data of a shape ([`crate::ext::payload::encode`]) has the attribute `local` after the fingerprint of the formatting of the words: the fingerprints stand in the order of their names, and
/// behind them only the word on the text block.
pub(super) fn follows_the_words(local: &str) -> bool {
    local == TEXT_BLOCK || (Key::parse(local).is_some() && *local > *Key::Format.attr())
}
