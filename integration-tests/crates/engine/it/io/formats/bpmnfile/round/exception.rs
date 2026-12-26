//! What the rule of there and back lets differ, as data. The comparison passes over nothing else.

use super::said::Said;

/// What a drawing says that has a line where the first one has a leader, and of a pool that was made round lanes that stood in none.
pub(super) const LEADER: &str = "a leader";
pub(super) const LINE: &str = "a line";
pub(super) const ROUND_ITS_LANES: &str = "made round its lanes";

/// The three exceptions. The first is the first sentence of every summary.
pub(super) const EXCEPTIONS: [Exception; 3] = [
    Exception {
        words: "Fonts, line styles, effects, themes, layers, comments and links are not in it.",
        frees: &[
            whatever("font"),
            whatever("line style"),
            whatever("effect"),
            whatever("theme"),
            whatever("layer"),
            whatever("comments"),
            whatever("links"),
        ],
    },
    Exception {
        words: "an annotation's leader, which comes back as an association",
        frees: &[
            Free { fact: "drawn as", first: Any::This(LEADER), second: Any::This(LINE) },
            // A leader has no path of its own: it runs from the box of its note.
            Free { fact: "path", first: Any::Nothing, second: Any::Thing },
        ],
    },
    Exception {
        words: "lanes without a pool, which come back in one",
        frees: &[
            Free { fact: "there", first: Any::Nothing, second: Any::This(ROUND_ITS_LANES) },
            Free { fact: "pool", first: Any::Nothing, second: Any::This(ROUND_ITS_LANES) },
        ],
    },
];

/// One exception of the rule.
pub(super) struct Exception {
    /// The words of the rule.
    pub(super) words: &'static str,
    pub(super) frees: &'static [Free],
}

/// A respect in which two drawings may differ, with what each says of it.
pub(super) struct Free {
    pub(super) fact: &'static str,
    first: Any,
    second: Any,
}

/// What a drawing may say for a [`Free`] to hold.
enum Any {
    Thing,
    Nothing,
    This(&'static str),
}

impl Any {
    fn holds(&self, said: Option<&Said>) -> bool {
        match self {
            Any::Thing => true,
            Any::Nothing => said.is_none(),
            Any::This(words) => said.is_some_and(|said| said.words() == *words),
        }
    }
}

/// `fact` may say anything in both drawings.
const fn whatever(fact: &'static str) -> Free {
    Free { fact, first: Any::Thing, second: Any::Thing }
}

/// Whether an exception lets the first drawing say `one` of `fact`, and the second `other`.
pub(super) fn is_free(fact: &str, one: Option<&Said>, other: Option<&Said>) -> bool {
    let mut frees = EXCEPTIONS.iter().flat_map(|exception| exception.frees);
    frees.any(|free| free.fact == fact && free.first.holds(one) && free.second.holds(other))
}
