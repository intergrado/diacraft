//! The card that asks for the name of a file, and its kind where there is a choice, when the host has no dialog of its own for it.

use std::path::Path;

use super::Purpose;
use super::file_place::NameChange;
use super::name_note::NameNote;
use crate::files::save_kinds::{SaveRequest, extension_of, names_kind, stem_of};

/// The card that asks for the name of a file, and its kind where there is a choice, when the host has no dialog of its own for it.
pub(crate) struct NameCard {
    pub(super) purpose: Purpose,
    pub(super) request: SaveRequest,
    pub(super) name: String,
    pub(super) kind: usize,
    /// What was changed of the name the card starts with before the card had it: the file name of the drawing was cut when it was read.
    carried: NameChange,
    /// The name field takes the keyboard when the card first appears.
    pub(super) fresh: bool,
}

impl NameCard {
    pub(super) fn new(purpose: Purpose, request: SaveRequest) -> NameCard {
        let kind = extension_of(request.name.trim()).and_then(|e| request.kinds.iter().position(|k| names_kind(k.extension, e))).unwrap_or(0);
        NameCard { purpose, name: request.name.clone(), request, kind, carried: NameChange::default(), fresh: true }
    }

    /// The card with `carried` changed of the name it starts with.
    pub(super) fn carrying(self, carried: NameChange) -> NameCard {
        NameCard { carried, ..self }
    }

    /// What the card says under the box: the name as the file will be written where that is not what stands there, or where the name offered is a changed one. `None` when the name is empty or written as it is.
    pub(super) fn note(&self) -> Option<NameNote> {
        let answer = self.answer()?;
        NameNote::of(&answer).or_else(|| {
            let offered = stem_of(self.name.trim()) == stem_of(self.request.name.trim());
            if offered { NameNote::carried(answer, self.carried) } else { None }
        })
    }

    /// The offered kind the name's extension names, if it names one.
    pub(super) fn kind_named(&self) -> Option<usize> {
        let extension = extension_of(self.name.trim())?;
        self.request.kinds.iter().position(|k| names_kind(k.extension, extension))
    }

    /// Chooses kind `n`: the name's extension becomes the kind's (added when the name has none of the offered kinds').
    pub(super) fn choose_kind(&mut self, n: usize) {
        let Some(kind) = self.request.kinds.get(n) else { return };
        let stem = match self.kind_named() {
            Some(_) => {
                let file = Path::new(self.name.trim()).file_name().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
                stem_of(&file).to_owned()
            }
            None => self.name.trim().trim_end_matches('.').to_owned(),
        };
        self.name = format!("{stem}.{}", kind.extension);
        self.kind = n;
    }

    /// The name the card gives: as typed when its extension is one of the kinds', else with the chosen kind's added. `None` when the name is empty.
    pub(super) fn answer(&self) -> Option<String> {
        let typed = self.name.trim();
        if typed.is_empty() || typed.chars().all(|c| c == '.') {
            return None;
        }
        if self.kind_named().is_some() {
            return Some(typed.to_owned());
        }
        let kind = self.request.kinds.get(self.kind)?;
        Some(format!("{}.{}", typed.trim_end_matches('.'), kind.extension))
    }
}
