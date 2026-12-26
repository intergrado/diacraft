//! The search for a face that draws a cluster: the order faces are looked at in, the test
//! made of each, and which face wins.

use super::{FontDb, FontStyle, Rank, Verdict, rank};
use crate::catalog::{Cov, Entry, Hint, Round, hint};
use crate::face::{Face, may_build, parts_of};

/// What a search asks of each face: the characters, and the parts to build the letter from where it is one that can be built.
#[derive(Clone, Copy)]
pub(super) struct Wanted<'a> {
    pub chars: &'a [char],
    pub parts: Option<&'a [char]>,
}

/// How well a face takes a search, the lower the better: how many of weight and slant differ from those asked, whether it builds the letter
/// and does not have it, and whether its family's upright faces that are not bold have it (0), build it (1) or do neither (2).
type Score = (u8, bool, u8);

impl<'a> Wanted<'a> {
    /// The same characters, asked of a face as they are: it is not asked to build the letter.
    fn as_they_are(self) -> Wanted<'a> {
        Wanted { parts: None, ..self }
    }

    /// As it is where `building`, else as the characters are.
    fn when(self, building: bool) -> Wanted<'a> {
        if building { self } else { self.as_they_are() }
    }
}

impl FontDb {
    /// The entry the search takes for `chars` in `style`, and whether a face that might have them could not be looked at. The faces are
    /// looked at in the rounds of [`Round`], whatever their style.
    pub(super) fn search_covering(&self, chars: &[char], style: FontStyle) -> (Option<usize>, bool) {
        let Some(&first) = chars.first() else { return (None, false) };
        let parts = parts_of(chars);
        let wanted = Wanted { chars, parts: parts.as_deref() };
        let mut cut = false;
        let found = [Round::Faces, Round::CarriedHan, Round::Handwriting]
            .into_iter()
            .find_map(|round| self.best_face(self.passes(first, round), wanted, style, &mut cut));
        (found.map(|(i, built)| self.nearest_of_family(i, wanted.when(built), style, &mut cut)), cut)
    }

    /// The first face of `candidates` with the best [`Score`], and whether it builds the letter. A face that cannot better the best so far
    /// is not loaded.
    fn best_face(
        &self,
        candidates: impl Iterator<Item = (Hint, usize)>,
        wanted: Wanted<'_>,
        style: FontStyle,
        cut: &mut bool,
    ) -> Option<(usize, bool)> {
        let mut best: Option<(Score, usize)> = None;
        for (_, i) in candidates {
            let Some(e) = self.entries.get(i) else { continue };
            let wrong = mismatch(e, style);
            if best.is_some_and(|(held, _)| held <= (wrong, false, 0)) {
                continue;
            }
            // Building costs a shaping: a face is asked for it only where a built letter could better the best.
            let building = best.is_none_or(|(held, _)| (wrong, true, 0) < held);
            let Some(built) = self.takes(e, wanted.when(building), cut) else { continue };
            let upright = if wrong == 0 && style != FontStyle::default() { self.upright_of_family(e, wanted, cut) } else { 0 };
            let score = (wrong, built, upright);
            if best.is_none_or(|(held, _)| score < held) {
                best = Some((score, i));
            }
            if score == (0, false, 0) {
                break;
            }
        }
        best.map(|((_, built, _), i)| (i, built))
    }

    /// The face of the family of the entry `found` that takes `wanted` with as much of `style` as `found` has, and is nearest in width
    /// and weight to what `style` asks, as a face named by its family is chosen; `found` where no other is.
    fn nearest_of_family(&self, found: usize, wanted: Wanted<'_>, style: FontStyle, cut: &mut bool) -> usize {
        let Some(e) = self.entries.get(found) else { return found };
        let Some(family) = e.keys.first() else { return found };
        let wrong = mismatch(e, style);
        let mut members: Vec<(Rank, usize)> =
            self.family_of(e).filter(|(_, f)| mismatch(f, style) == wrong).map(|(i, f)| (rank(f, style, family), i)).collect();
        members.sort_by_key(|(r, _)| *r);
        let taken = members.into_iter().find(|(_, i)| self.entries.get(*i).is_some_and(|f| self.takes(f, wanted, cut).is_some()));
        taken.map_or(found, |(_, i)| i)
    }

    /// How the upright faces of the family of `e` that are not bold take `wanted`: 0 where one has it, 1 where one builds it, 2 where none
    /// does.
    fn upright_of_family(&self, e: &Entry, wanted: Wanted<'_>, cut: &mut bool) -> u8 {
        let mut level = 2;
        for (_, f) in self.family_of(e).filter(|(_, f)| mismatch(f, FontStyle::default()) == 0) {
            match self.takes(f, wanted.when(level > 1), cut) {
                Some(false) => return 0,
                Some(true) => level = 1,
                None => {}
            }
        }
        level
    }

    /// The faces of the family of `e`, those of its typographic name, in the order lookups use: the ones of the same round of the search
    /// as `e`, and none of a system's last-resort faces.
    fn family_of<'a>(&'a self, e: &'a Entry) -> impl Iterator<Item = (usize, &'a Entry)> + 'a {
        let members = e.keys.first().and_then(|family| self.by_key.get(family)).into_iter().flatten();
        members
            .filter_map(move |&i| self.entries.get(i).map(|f| (i, f)))
            .filter(move |(_, f)| f.keys.first() == e.keys.first() && f.round == e.round && !f.is_system_last_resort())
    }

    /// Does the search take the face of `e` for `wanted`, and if so, does the face build the letter? A face that may take them and could not
    /// be looked at sets `cut`; a damaged one is skipped for good.
    fn takes(&self, e: &Entry, wanted: Wanted<'_>, cut: &mut bool) -> Option<bool> {
        match self.judge(e, wanted).0 {
            Verdict::Draws => return Some(false),
            Verdict::Composes => return Some(true),
            // A face that can't be held right now may be wanted later.
            Verdict::NotLoaded => *cut |= !e.face_failed(),
            Verdict::OverBudget => *cut = true,
            Verdict::PicturesOnly | Verdict::Lacks | Verdict::Unreadable => {}
        }
        None
    }

    /// The faces of `round`, each once, with the pass it is looked at in for `first`: by what its `OS/2` ranges say of it (declared, silent,
    /// denied), in [`FontDb::order`] within each. A system's last-resort face draws a box for anything, so it is never looked at
    /// ([`Entry::is_system_last_resort`]).
    pub(super) fn passes(&self, first: char, round: Round) -> impl Iterator<Item = (Hint, usize)> + '_ {
        [Hint::Declared, Hint::Silent, Hint::Denied].into_iter().flat_map(move |pass| {
            self.order.iter().copied().filter_map(move |i| {
                let e = self.entries.get(i)?;
                (e.round == round && !e.is_system_last_resort() && hint(&e.info.ranges, first) == pass).then_some((pass, i))
            })
        })
    }

    /// What the search makes of one entry for `wanted`, and its face where the face has or builds the letter and loaded: the one test of
    /// the search and of [`FontDb::explain_cover`].
    pub(super) fn judge<'e>(&self, e: &'e Entry, wanted: Wanted<'_>) -> (Verdict, Option<&'e Face>) {
        let coverage = match e.coverage(&self.budgets) {
            Cov::Known(c) => c,
            Cov::Unreadable => return (Verdict::Unreadable, None),
            Cov::OverBudget => return (Verdict::OverBudget, None),
        };
        let has_all = wanted.chars.iter().all(|ch| coverage.contains(*ch));
        let buildable = wanted.parts.is_some_and(|parts| may_build(parts, |c| coverage.contains(c)));
        if !has_all && !buildable {
            return (Verdict::Lacks, None);
        }
        let Some(face) = e.face(&self.budgets) else { return (Verdict::NotLoaded, None) };
        // A face that holds pictures of glyphs (a colour emoji face) is used only if it draws each: the renderer draws outlines, so a
        // glyph that is a picture alone, with a blank outline or one of points that enclose nothing, would be drawn as nothing.
        if has_all && (!face.has_pictures() || wanted.chars.iter().all(|ch| face.draws(*ch))) {
            (Verdict::Draws, Some(face))
        } else if buildable && face.builds(wanted.chars) {
            (Verdict::Composes, Some(face))
        } else if has_all {
            (Verdict::PicturesOnly, Some(face))
        } else {
            (Verdict::Lacks, None)
        }
    }
}

/// How a face's weight and slant differ from `style`: 0 where both are as asked, 2 where neither is.
pub(super) fn mismatch(e: &Entry, style: FontStyle) -> u8 {
    u8::from(e.info.bold != style.bold) + u8::from(e.info.italic != style.italic)
}
