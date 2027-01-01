//! The read of another program's formats.

use std::collections::VecDeque;
use std::sync::Arc;

use diacraft_clipboard::ClipboardError;
use diacraft_engine::external::{self, Content, External, Kind, Read};

use super::super::ShapesOffer;
use super::super::external::Candidate;
use super::{Deferred, Phase, changed};

/// The read of another program's formats.
#[derive(Debug)]
pub(super) struct Foreign {
    /// The formats still to try, best first, without the list of files.
    pub(super) candidates: VecDeque<Candidate>,
    /// The list of files, read before the others and taken only when it holds a picture (the ruling on Q8).
    pub(super) probe: Option<Candidate>,
    /// What the list of files gave, used when no format above it gives content.
    pub(super) deferred: Option<Deferred>,
    /// The words of the HTML, held while the rich text is asked for its own.
    pub(super) held: Option<Arc<External>>,
    /// Whether a format listed before the first picture gave words, or could not be read.
    pub(super) led: bool,
    /// The names listed when the read began, sorted.
    pub(super) listed: Vec<String>,
    /// Why the formats tried held nothing, or why a format there is not read.
    pub(super) why: Option<String>,
    /// Why the first format passed over could not be pasted, said when nothing is.
    pub(super) passed: Option<String>,
    pub(super) phase: Phase,
}

impl Foreign {
    /// `offer` as what the read gives, or kept until the formats above a list of files have had their try, when it is that list's (`probe`).
    pub(super) fn offer_or_defer(&mut self, probe: bool, offer: ShapesOffer) -> Option<ShapesOffer> {
        if probe {
            self.deferred = Some(Deferred::Offer(offer));
            None
        } else {
            Some(offer)
        }
    }

    /// Passes over the format read: the next is tried, and `why` is said when nothing is pasted, unless an earlier format's words are kept.
    pub(super) fn pass(&mut self, why: String) {
        self.passed = self.passed.take().or(Some(why));
    }

    /// Takes what a format asked for its words gave. The rich text is taken before the HTML where both hold words, and only where one of the two that
    /// stands before the first picture does. → the end of the read, where it ends here.
    pub(super) fn word_probe(
        &mut self,
        candidate: &Candidate,
        answer: Result<Option<Vec<u8>>, ClipboardError>,
        before: Option<u64>,
    ) -> Option<ShapesOffer> {
        match answer {
            Ok(None) => return Some(changed()),
            Ok(Some(bytes)) => {
                if let Some(found) = self.words_of(candidate, external::read(candidate.kind, &bytes)) {
                    self.take(found, before);
                    return None;
                }
            }
            Err(_) => {}
        }
        if !self.asks_words()
            && self.led
            && let Some(found) = self.held.take()
        {
            self.take(found, before);
        }
        None
    }

    /// What the read of a format asked for its words gives to paste now. HTML words wait for the rich text's. HTML or rich text that holds a diagram leaves
    /// the formats to their own order; one that holds only a picture, or nothing, holds no words, and the next format is asked.
    fn words_of(&mut self, candidate: &Candidate, read: Result<Read, String>) -> Option<Arc<External>> {
        match read {
            Ok(Read::Content(found)) => match found.content {
                Content::Text(_) => {
                    self.led |= candidate.before_picture;
                    if candidate.kind != Kind::Rtf && self.asks_words() {
                        self.held = Some(Arc::from(found));
                    } else if self.led {
                        return Some(Arc::from(found));
                    }
                }
                Content::Picture(_) => {}
                Content::Shapes(_) | Content::Files(_) => self.candidates.retain(|other| !other.words_first),
            },
            Ok(Read::Waits(_)) => self.candidates.retain(|other| !other.words_first),
            Ok(Read::Nothing(why)) => {
                self.candidates.retain(|other| other.format != candidate.format);
                self.why = self.why.take().or(why);
            }
            // Words that cannot be read give way to the other's.
            Ok(Read::Skipped(why)) => {
                self.candidates.retain(|other| other.format != candidate.format);
                self.pass(why);
                self.led |= candidate.before_picture;
            }
            // So does a broken one; where nothing else is taken, its turn says why.
            Err(_) => self.led |= candidate.before_picture,
        }
        None
    }

    /// Whether another format is asked for its words.
    fn asks_words(&self) -> bool {
        self.candidates.front().is_some_and(|candidate| candidate.words_first)
    }

    /// Keeps `found` as what the read gives, once the clipboard is seen not to have changed.
    fn take(&mut self, found: Arc<External>, before: Option<u64>) {
        self.phase = match before {
            Some(before) => Phase::Counted { before, found },
            None => Phase::Listing { found },
        };
    }

    /// Ends the read once no format is left to try: with what the list of files gave if it held no picture, else with the reasons the formats gave.
    pub(super) fn finish(&mut self, before: Option<u64>) -> Option<ShapesOffer> {
        if self.probe.is_some() || !self.candidates.is_empty() {
            return None;
        }
        match self.deferred.take() {
            Some(Deferred::Content(found)) => {
                self.phase = match before {
                    Some(before) => Phase::Counted { before, found },
                    None => Phase::Listing { found },
                };
                None
            }
            Some(Deferred::Nothing(why)) => {
                self.why = self.why.take().or(why);
                Some(self.nothing())
            }
            Some(Deferred::Offer(offer)) => Some(offer),
            None => Some(self.nothing()),
        }
    }

    /// What a read that pasted nothing says: why the first format passed over could not be pasted, else why the formats held nothing or were not read.
    fn nothing(&mut self) -> ShapesOffer {
        self.passed.take().or_else(|| self.why.take()).map_or(ShapesOffer::Other, ShapesOffer::Refused)
    }
}
