//! The list of the masters that may share a drawing (`alike.tsv`), and what differs between it and what is drawn alike.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::stencil::builtin_stencil;

/// Why a group may share a drawing.
const REASONS: [&str; 9] = ["size", "turn", "words", "fill", "line", "notation", "hidden", "report", "open"];

/// The rows of the list, by stencil.
pub(crate) struct AlikeList {
    stencils: BTreeMap<String, Vec<Row>>,
}

/// One group of the list: the masters that share a drawing, by id, those of them that are still to be drawn anew among them.
pub(super) struct Row {
    pub(super) masters: BTreeSet<String>,
    pub(super) to_draw: Vec<String>,
}

impl AlikeList {
    /// Reads `alike.tsv`: `stencil`, `why`, the masters that may share a drawing, those to draw, those that wait for a look. A master is named without its stencil's prefix where it has that
    /// one, and each list is `-` when it is empty. A line that is not so fails the test.
    pub(crate) fn parse(table: &str) -> AlikeList {
        let mut stencils: BTreeMap<String, Vec<Row>> = BTreeMap::new();
        for line in table.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let columns: Vec<&str> = line.split('\t').collect();
            let [stencil, why, may, to_draw, open] = columns.as_slice() else { panic!("an alike row has five columns: {line:?}") };
            assert!(REASONS.contains(why), "unknown reason: {line:?}");
            let ids = |column: &str| -> Vec<String> { column.split(' ').filter(|w| *w != "-").map(|w| id_of(stencil, w)).collect() };
            let to_draw = ids(to_draw);
            let all: Vec<String> = ids(may).into_iter().chain(to_draw.iter().cloned()).chain(ids(open)).collect();
            let masters: BTreeSet<String> = all.iter().cloned().collect();
            assert_eq!(masters.len(), all.len(), "a master named twice: {line:?}");
            stencils.entry((*stencil).to_owned()).or_default().push(Row { masters, to_draw });
        }
        for (stencil, rows) in &stencils {
            let named: Vec<&String> = rows.iter().flat_map(|r| &r.masters).collect();
            assert_eq!(named.iter().collect::<BTreeSet<_>>().len(), named.len(), "{stencil}: a master in two rows");
        }
        AlikeList { stencils }
    }

    pub(super) fn stencils(&self) -> impl Iterator<Item = (&String, &Vec<Row>)> {
        self.stencils.iter()
    }

    /// The masters of `stencil` that are still to be drawn anew.
    pub(super) fn to_draw(&self, stencil: &str) -> BTreeSet<&str> {
        self.stencils.get(stencil).into_iter().flatten().flat_map(|r| &r.to_draw).map(String::as_str).collect()
    }

    /// What differs between the rows of `stencil` and the `groups` that are drawn alike in it, one line for each: none when each row is a group and each group a row.
    pub(super) fn differences(&self, stencil: &str, groups: &[BTreeSet<String>]) -> Vec<String> {
        let rows: &[Row] = self.stencils.get(stencil).map_or(&[], Vec::as_slice);
        let mut found = Vec::new();
        for group in groups.iter().filter(|group| !rows.iter().any(|row| &row.masters == *group)) {
            found.push(format!("{stencil}: drawn alike, and no row of the list names exactly these: {}", names(stencil, group.iter())));
        }
        for row in rows.iter().filter(|row| !groups.contains(&row.masters)) {
            let together = |m: &String| groups.iter().any(|g| g.contains(m) && g.iter().any(|o| o != m && row.masters.contains(o)));
            let gone: Vec<&String> = row.masters.iter().filter(|m| !together(m)).collect();
            if gone.is_empty() {
                found.push(format!("{stencil}: the row {} is not one group as it is drawn", names(stencil, row.masters.iter())));
            } else {
                found.push(format!("{stencil}: take out {}, which no longer looks like the others of its row", names(stencil, gone.into_iter())));
            }
        }
        found
    }
}

/// The master a row means by `word`: `stencil.word` where the stencil lists a master of that id, else `word` (an id of another stencil's, or one with no prefix).
fn id_of(stencil: &str, word: &str) -> String {
    let prefixed = format!("{stencil}.{word}");
    let has = builtin_stencil(stencil).is_some_and(|s| s.listed().any(|m| m.id == prefixed));
    if has { prefixed } else { word.to_owned() }
}

/// The masters as the list writes them: without the stencil's prefix.
fn names<'a>(stencil: &str, masters: impl Iterator<Item = &'a String>) -> String {
    let prefix = format!("{stencil}.");
    masters.map(|m| m.strip_prefix(&prefix).unwrap_or(m)).collect::<Vec<_>>().join(" ")
}
