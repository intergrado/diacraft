//! A reason's row that a text can be matched with in more than one way.

/// A row of a reason with two or more pieces of words after its places: a text that holds those words often can be matched with it in many ways.
pub(super) struct Branching {
    /// The words before the first place, which the text begins with.
    lead: String,
    /// The words after each place, in the order of the row.
    marks: Vec<String>,
}

impl Branching {
    /// The row whose English text is `source`; `None` when at most one piece of words follows a place, for then the ways are no more than the bytes of a text.
    pub(super) fn of(source: &str) -> Option<Branching> {
        let mut pieces = Vec::new();
        let mut words = String::new();
        let mut rest = source;
        while let Some((before, on)) = rest.find(['{', '}']).and_then(|at| rest.split_at_checked(at)) {
            words.push_str(before);
            let mut chars = on.chars();
            let Some(brace) = chars.next() else { break };
            let after = chars.as_str();
            if let Some(more) = after.strip_prefix(brace) {
                words.push(brace);
                rest = more;
            } else if let Some((_, more)) = after.split_once('}').filter(|_| brace == '{') {
                pieces.push(std::mem::take(&mut words));
                rest = more;
            } else {
                words.push(brace);
                rest = after;
            }
        }
        words.push_str(rest);
        pieces.push(words);
        let mut pieces = pieces.into_iter();
        let lead = pieces.next()?;
        let marks: Vec<String> = pieces.filter(|words| !words.is_empty()).collect();
        (marks.len() > 1).then_some(Branching { lead, marks })
    }

    /// The most places of `text` that are tried to match it with the row.
    pub(super) fn steps(&self, text: &str) -> usize {
        let Some(rest) = text.strip_prefix(self.lead.as_str()) else { return 0 };
        places_tried(self.marks.iter().map(|mark| occurrences(rest, mark)))
    }
}

/// The places tried to part a text among pieces of words that stand in it as often as `counts` says, in the order of the row: each place of a piece once for each way to part the text before it.
/// None after a piece that does not stand in the text.
fn places_tried(counts: impl Iterator<Item = usize>) -> usize {
    let (mut ways, mut steps) = (1_usize, 0_usize);
    for count in counts {
        ways = ways.saturating_mul(count);
        if ways == 0 {
            break;
        }
        steps = steps.saturating_add(ways);
    }
    steps
}

/// How often `words`, which are not empty, stand in `text`, also over each other.
fn occurrences(text: &str, words: &str) -> usize {
    let mut found = 0_usize;
    let mut rest = text;
    while let Some(here) = rest.find(words).and_then(|at| rest.get(at..)) {
        found = found.saturating_add(1);
        let mut chars = here.chars();
        chars.next();
        rest = chars.as_str();
    }
    found
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/i18n/src/catalogs/messages/branching/kani_proofs.rs"]
mod kani_proofs;
