//! **The built-in masters whose corners stay sharp under every theme** (`docs/commands/themes.md`): technical symbols, icons and
//! frames, whose notation is square. The `Rounding` of 0 is written where that of the parts that meet is (`square.rs`), when a theme links the master, and so the master keeps its identity.
//!
//! The table `sharp/masters.tsv` has a line for each stencil that has some, in the order of their ids: the stencil, `*` or `+`, and names of masters parted by blanks. `*` is every master of the stencil
//! but those named, and `+` is those named. `word-*` names each master whose name begins so. A master whose id has no stencil in it, such as a basic shape, stands on the line of the stencil `-`.

/// The table.
const MASTERS: &str = include_str!("sharp/masters.tsv");

/// The stencil column of the masters whose ids name none.
const NONE: &str = "-";

/// A line of the table.
#[derive(Clone, Copy, Debug)]
struct Line {
    stencil: &'static str,
    /// Whether the line speaks for every master of the stencil but those it names.
    all: bool,
    names: &'static str,
}

/// Whether the master `id` keeps sharp corners under every theme.
pub(super) fn stays_sharp(id: &str) -> bool {
    let (stencil, name) = id.split_once('.').unwrap_or((NONE, id));
    lines().find(|line| line.stencil == stencil).is_some_and(|line| line.names.split_whitespace().any(|named| is_named(name, named)) != line.all)
}

/// Whether `named`, a word of the table, names the master `name`.
fn is_named(name: &str, named: &str) -> bool {
    named.strip_suffix('*').map_or(name == named, |start| name.starts_with(start))
}

fn lines() -> impl Iterator<Item = Line> {
    MASTERS.lines().filter(|line| !line.starts_with('#')).filter_map(|line| {
        let mut columns = line.split('\t');
        Some(Line { stencil: columns.next()?, all: columns.next()? == "*", names: columns.next().unwrap_or_default() })
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/theme/masters/sharp/tests.rs"]
mod tests;
