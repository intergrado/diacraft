//! Where the lines of a paragraph may break.

mod asian;
mod rule;

use unicode_linebreak::{BreakClass, break_property, linebreaks};

use rule::{Rule, Sides};

use crate::breaking::is_nothing;
use crate::formats::RunStyle;
use crate::prepare::Kind;
use crate::shape::{Cluster, Shaped};

/// Where the lines of a paragraph may break, each place named by the cluster that would start the next line.
pub(crate) struct Places {
    between: Vec<bool>,
    /// In a block whose words stay whole, the places inside a word that a line with no other place may end at; `None` where a word is cut at any letter.
    inside: Option<Vec<bool>>,
}

impl Places {
    /// The places of `shaped`, whose runs are of `styles`. Each place between words is that of the rule of the language of the run that holds the cluster before it.
    ///
    /// Where `whole_words` keeps the words whole the places are Unicode's, but that nothing breaks straight after a tab, a slash or a question mark, so that a web
    /// address is one word but for its hyphens, and a line ends behind a hyphen before a digit too. The only places inside a word are beside a letter of a script
    /// that sets no spaces between its words (Thai, Lao, Khmer, Burmese): no dictionary says where those end.
    pub(crate) fn of(shaped: &Shaped, whole_words: bool, styles: &[RunStyle<'_>]) -> Places {
        let between = if whole_words { kept_whole(shaped) } else { by_language(shaped, styles) };
        let inside = whole_words.then(|| beside_unspaced(shaped));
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

/// Whether a line of a run in `lang` that ends between `before` and `after` cuts no word: one of the two is an ideograph or a kana, and the language ends
/// lines beside those, as Japanese, Chinese and Thai do.
pub fn ends_lines_beside_ideograph(before: char, after: char, lang: &str) -> bool {
    Rule::of(lang) != Rule::Spaced && (asian::is_asian(before) || asian::is_asian(after))
}

/// The places of the runs' languages, one pass over the clusters. Under a Thai run they are Unicode's, found in a pass of their own.
fn by_language(shaped: &Shaped, styles: &[RunStyle<'_>]) -> Vec<bool> {
    let clusters = &shaped.clusters;
    let mut between = vec![false; clusters.len() + 1];
    // The rule of the run asked for last, since a paragraph is a few runs of many clusters.
    let mut known: Option<(u32, Rule)> = None;
    // Whether the spaces that end here hold one a line may end behind, and the last character before the place that a line would end with.
    let (mut spaces, mut seen, mut thai) = (false, None, false);
    for (i, (before, after)) in (1..).zip(clusters.iter().zip(clusters.iter().skip(1))) {
        let first = first_char(shaped, before);
        if before.space {
            spaces |= rule::ends_behind(first);
        } else {
            spaces = false;
            if !is_nothing(before) {
                seen = Some(first);
            }
        }
        // The run that holds the character before the place decides it.
        let rule = known.filter(|(run, _)| *run == before.run).map_or_else(|| rule_of(styles, before), |(_, rule)| rule);
        known = Some((before.run, rule));
        if rule == Rule::Thai {
            thai = true;
            continue;
        }
        let sides = Sides {
            before: first,
            after: first_char(shaped, after),
            seen,
            nothing: is_nothing(before),
            spaces: before.space && spaces,
            tab: before.kind == Kind::Tab,
            tab_follows: after.kind == Kind::Tab,
            soft_hyphen: before.kind == Kind::SoftHyphen,
            space_follows: after.space,
        };
        if let Some(place) = between.get_mut(i) {
            *place = rule.ends(&sides);
        }
    }
    if thai {
        unicode(shaped, &mut between, |i, _| i.checked_sub(1).and_then(|b| clusters.get(b)).is_some_and(|c| rule_of(styles, c) == Rule::Thai));
    }
    between
}

/// The places of a block whose words stay whole.
fn kept_whole(shaped: &Shaped) -> Vec<bool> {
    let clusters = &shaped.clusters;
    let mut between = vec![false; clusters.len() + 1];
    unicode(shaped, &mut between, |_, byte| !shaped.text.get(..byte).is_some_and(|before| before.ends_with(['/', '?'])));
    // draw.io ends a line behind a hyphen before a digit too, where a letter or a digit stands before the hyphen: a minus sign goes with its number.
    for (i, three) in clusters.windows(3).enumerate() {
        let [word, hyphen, digit] = three else { continue };
        if first_char(shaped, hyphen) == '-'
            && first_char(shaped, digit).is_numeric()
            && first_char(shaped, word).is_alphanumeric()
            && let Some(place) = between.get_mut(i + 2)
        {
            *place = true;
        }
    }
    between
}

/// Marks in `between` the places Unicode's line breaking gives that `keep` takes, by the place and the byte it is at. Nothing breaks straight after a tab.
fn unicode(shaped: &Shaped, between: &mut [bool], keep: impl Fn(usize, usize) -> bool) {
    let clusters = &shaped.clusters;
    let after_tab = |i: usize| i.checked_sub(1).and_then(|before| clusters.get(before)).is_some_and(|c| c.kind == Kind::Tab);
    for (byte, _) in linebreaks(&shaped.text) {
        let i = clusters.partition_point(|c| c.byte < byte);
        if clusters.get(i).is_some_and(|c| c.byte == byte)
            && !after_tab(i)
            && keep(i, byte)
            && let Some(place) = between.get_mut(i)
        {
            *place = true;
        }
    }
}

/// The places inside a word that stays whole: beside a letter of a script that sets no spaces between its words.
fn beside_unspaced(shaped: &Shaped) -> Vec<bool> {
    let clusters = &shaped.clusters;
    let unspaced: Vec<bool> = clusters.iter().map(|c| is_unspaced(first_char(shaped, c))).collect();
    let beside = |i: usize| unspaced.get(i).copied().unwrap_or(false);
    let after_tab = |i: usize| i.checked_sub(1).and_then(|before| clusters.get(before)).is_some_and(|c| c.kind == Kind::Tab);
    (0..clusters.len()).map(|i| i > 0 && !after_tab(i) && (beside(i) || beside(i - 1))).collect()
}

/// The first character of a cluster, a space for none.
fn first_char(shaped: &Shaped, cluster: &Cluster) -> char {
    shaped.text.get(cluster.byte..).and_then(|text| text.chars().next()).unwrap_or(' ')
}

/// The rule of the language of the run of `cluster`.
fn rule_of(styles: &[RunStyle<'_>], cluster: &Cluster) -> Rule {
    Rule::of(styles.get(cluster.run as usize).map_or("", |style| style.line_lang))
}

/// Whether `c` is a letter of a script that sets no spaces between its words.
fn is_unspaced(c: char) -> bool {
    break_property(u32::from(c)) == BreakClass::ComplexContext
}
