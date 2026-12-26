//! The ranking of the candidates for the words typed, kept so that it is made once for them, for the commands run last and for the language, not once a frame.

use diacraft_help::MAX_COMMAND_ROWS;
use diacraft_help::fold::Casing;
use diacraft_help::rank::{Candidate as Ranked, English, rank};
use diacraft_i18n::Lang;

use super::super::candidates;

/// The candidates ranked, and what they were ranked for.
pub(super) struct Ranking {
    words: String,
    recent: Vec<String>,
    language: (usize, Lang),
    found: Vec<usize>,
}

impl Ranking {
    /// The candidates for `words` with the commands run last `recent`, at most the rows of the list: those of `kept` where nothing that ranks them has changed.
    pub(super) fn of<'a>(kept: &'a mut Option<Ranking>, words: &str, recent: &[String]) -> &'a [usize] {
        let language = candidates::language_now();
        let made = kept.take().filter(|kept| kept.words == words && kept.recent == recent && kept.language == language);
        let made = made.unwrap_or_else(|| Ranking {
            words: words.to_owned(),
            recent: recent.to_vec(),
            language,
            found: ranked(words, recent, MAX_COMMAND_ROWS),
        });
        &kept.insert(made).found
    }
}

/// The candidates that match `words`, best first: at most `limit`. Words of the window's language, in the letters of that language, and English words both find a candidate.
pub(super) fn ranked(words: &str, recent: &[String], limit: usize) -> Vec<usize> {
    let all = candidates::all();
    let translated: Vec<(&str, Vec<&str>, Vec<&str>)> = if diacraft_i18n::current() == Lang::EN {
        Vec::new()
    } else {
        all.iter().map(|c| (c.caption(), c.place_shown(), c.keywords_shown())).collect()
    };
    let listed: Vec<Ranked<'_>> = all
        .iter()
        .enumerate()
        .map(|(n, c)| {
            let (label, place, keywords, english) = match translated.get(n) {
                Some((label, place, keywords)) => {
                    let english = English { label: c.label, place: &c.place, keywords: &c.keywords };
                    (*label, place.as_slice(), keywords.as_slice(), Some(english))
                }
                None => (c.label, c.place.as_slice(), c.keywords.as_slice(), None),
            };
            Ranked {
                label,
                place,
                keywords,
                english,
                order: u32::try_from(n).unwrap_or(u32::MAX),
                recent: recent.iter().position(|id| id == c.id).and_then(|p| u32::try_from(p).ok()),
            }
        })
        .collect();
    let casing = Casing::for_language(diacraft_i18n::catalogs().info(diacraft_i18n::current()).code);
    rank(words, &listed, casing, limit).into_iter().map(|hit| hit.index).collect()
}
