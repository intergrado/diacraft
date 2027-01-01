//! The rule a run's language ends its lines by.

use super::asian;

/// The rule a run's language ends its lines by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Rule {
    /// Every language but the three below, Korean among them, and no language: a line ends after spaces, a hyphen, a slash, a backslash, a dash or a soft
    /// hyphen, before a tab, and nowhere else.
    Spaced,
    /// The places of `Spaced`, and between ideographs and kana.
    Japanese,
    Chinese,
    /// Thai, which sets no spaces between its words. No dictionary says where those end, so the places are Unicode's.
    Thai,
}

/// What stands at a place: the first characters of the clusters before and behind it, and what else the rule asks of them.
pub(super) struct Sides {
    pub before: char,
    pub after: char,
    /// The last character before the place that draws something, the spaces aside: what the line would end with.
    pub seen: Option<char>,
    /// The cluster before draws nothing, so what is seen through it stands beside the place.
    pub nothing: bool,
    /// The cluster before is a space, and the spaces that end there hold one that a line may end behind.
    pub spaces: bool,
    /// The cluster before is a tab, and the cluster behind is one.
    pub tab: bool,
    pub tab_follows: bool,
    pub soft_hyphen: bool,
    /// The cluster behind is a space: a line never starts with one.
    pub space_follows: bool,
}

impl Rule {
    /// The rule of the language `lang`, a culture name such as `ja-JP`, by its primary subtag.
    pub(super) fn of(lang: &str) -> Rule {
        let primary = lang.split(['-', '_']).next().unwrap_or("");
        let is = |name: &str| primary.eq_ignore_ascii_case(name);
        if is("ja") {
            Rule::Japanese
        } else if is("zh") {
            Rule::Chinese
        } else if is("th") {
            Rule::Thai
        } else {
            Rule::Spaced
        }
    }

    /// Whether a line may end at the place of `sides`. A no-break space and a word joiner allow no break on either side, but that a line may end behind a space
    /// that stands before a no-break space: what a browser writes for a double space. A tab goes with the word behind it, so a line may end before one and
    /// never straight after one, but between two.
    pub(super) fn ends(self, sides: &Sides) -> bool {
        let Sides { before, after, seen, nothing, spaces, tab, tab_follows, soft_hyphen, space_follows } = *sides;
        if space_follows || (tab && !tab_follows) || joins(before) || (joins(after) && !(spaces && is_no_break_space(after))) {
            return false;
        }
        // A dash that no space stands before goes with what it follows.
        let dash_follows = matches!(after, '\u{2013}' | '\u{2014}') && !spaces;
        let spaced = tab_follows || (!dash_follows && (spaces || soft_hyphen || matches!(before, '-' | '/' | '\\' | '\u{2013}' | '\u{2014}')));
        let japanese = self == Rule::Japanese;
        match self {
            Rule::Japanese | Rule::Chinese => {
                let beside = seen.filter(|_| nothing).unwrap_or(before);
                (spaced || asian::between(beside, after)) && asian::may_start(after, japanese) && seen.is_none_or(|c| asian::may_end(c, japanese))
            }
            Rule::Spaced | Rule::Thai => spaced,
        }
    }
}

/// Whether a line may end behind a run of spaces that holds `c`: the space, and the en, em and three-per-em spaces.
pub(super) fn ends_behind(c: char) -> bool {
    matches!(c, ' ' | '\u{2002}'..='\u{2004}')
}

/// Whether `c` joins what stands on either side of it: a no-break space of [`is_no_break_space`] or a word joiner.
fn joins(c: char) -> bool {
    is_no_break_space(c) || matches!(c, '\u{2060}' | '\u{FEFF}')
}

/// Whether `c` is a no-break space, a figure space or a narrow no-break space.
fn is_no_break_space(c: char) -> bool {
    matches!(c, '\u{00A0}' | '\u{2007}' | '\u{202F}')
}
