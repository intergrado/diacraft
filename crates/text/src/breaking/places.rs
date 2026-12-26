//! Where the lines of a paragraph may break.

use unicode_linebreak::{BreakClass, break_property, linebreaks};

use crate::prepare::Kind;
use crate::shape::Shaped;

/// Where the lines of a paragraph may break, each place named by the cluster that would start the next line.
pub(crate) struct Places {
    between: Vec<bool>,
    /// In a block whose words stay whole, the places inside a word that a line with no other place may end at; `None` where a word is cut at any letter.
    inside: Option<Vec<bool>>,
}

impl Places {
    /// The places of `shaped`. Those between words are Unicode's, except that nothing may break straight after a tab (break only at spaces), and a
    /// no-break space, a soft hyphen and a zero-width space take their Unicode behaviour.
    ///
    /// Where `whole_words` keeps the words whole there is no place behind a slash or a question mark, so that a web address is one word but for its hyphens, and
    /// the only places inside a word are beside a letter of a script that sets no spaces between its words (Thai, Lao, Khmer, Burmese): no dictionary says where
    /// those end.
    pub(crate) fn of(shaped: &Shaped, whole_words: bool) -> Places {
        let clusters = &shaped.clusters;
        let after_tab = |i: usize| i.checked_sub(1).and_then(|before| clusters.get(before)).is_some_and(|c| c.kind == Kind::Tab);
        let mut between = vec![false; clusters.len() + 1];
        for (byte, _) in linebreaks(&shaped.text) {
            let i = clusters.partition_point(|c| c.byte < byte);
            let joined = whole_words && shaped.text.get(..byte).is_some_and(|before| before.ends_with(['/', '?']));
            if clusters.get(i).is_some_and(|c| c.byte == byte)
                && !joined
                && !after_tab(i)
                && let Some(place) = between.get_mut(i)
            {
                *place = true;
            }
        }
        let inside = whole_words.then(|| {
            let unspaced: Vec<bool> =
                clusters.iter().map(|c| shaped.text.get(c.byte..).and_then(|text| text.chars().next()).is_some_and(is_unspaced)).collect();
            let beside = |i: usize| unspaced.get(i).copied().unwrap_or(false);
            (0..clusters.len()).map(|i| i > 0 && !after_tab(i) && (beside(i) || beside(i - 1))).collect()
        });
        Places { between, inside }
    }

    /// Whether a line may start at cluster `i`, between two words.
    pub(crate) fn between(&self, i: usize) -> bool {
        self.between.get(i).copied().unwrap_or(false)
    }

    /// Whether a line with no place between words may start at cluster `i` in a block whose words stay whole.
    pub(crate) fn inside(&self, i: usize) -> bool {
        self.inside.as_ref().and_then(|places| places.get(i)).copied().unwrap_or(false)
    }

    /// Whether the words of the block stay whole.
    pub(crate) fn whole_words(&self) -> bool {
        self.inside.is_some()
    }
}

/// Whether `c` is a letter of a script that sets no spaces between its words.
fn is_unspaced(c: char) -> bool {
    break_property(u32::from(c)) == BreakClass::ComplexContext
}
