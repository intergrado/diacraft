//! The key table of draw.io's library shapes (S-R50): which names stand for one of DiaCraft's masters, or for an outline of M-GEO. A few shapes draw.io draws itself, whose names hold no library (`umlActor`), have rows too, read the same way.
//!
//! **One data file**, `library_keys.tsv`, parsed once: a header, then a row for each key. The **key** is a `shape` value as draw.io writes it, or `shape|icon` for
//! a shape that names its icon by another key (`resIcon`, `prIcon`, `grIcon`); the **master** is the id of a built-in master (the engine's test holds every row
//! to it), or an outline for the kind `figure`; the **condition** chooses among a name's rows ([`choose`]): `any`, clauses joined by `;`
//! (the module `test`), or `turns`, which turns the master by `direction`. No row of a name follows one with no condition or with `turns`. The file is
//! read **only while a draw.io file is read**: no key is an alias, a search word, a listing or a tooltip of DiaCraft's.
//!
//! **What a save needs** stays in a `User` row, so that draw.io draws the shape again: a block arrow keeps its `direction`, `dy` and `notch` in [`ARROW_VALUES_ROW`] (`arrow_values`), and
//! a BPMN or C4 shape the values that drew it in [`VALUES_ROW`] (`box_values`), whether it is drawn as a master or stays a box. Every library shape keeps the settings that the reader
//! does not read in [`PARAMS_ROW`] ([`params_of`]).
//!
//! **An outline draw.io draws itself** (a `cloud`, a `folder`) has a `figure` row of its own name: it keeps its name, and in [`VALUES_ROW`] the values that drew it. A save writes it back by
//! its name while its outline is still the one that [`Figure`] builds from them.

pub mod bpmn_words;
mod figure;
mod kept;
mod params;
mod row;
mod test;

pub use figure::{Built, Figure};
pub use params::{PARAMS_ROW, Params, params_of};
pub use row::{Kind, Row, rows, values_of};

pub(crate) use kept::box_values;
pub(crate) use params::is_library_shape;
use std::collections::HashMap;
use std::io::Read as _;
use std::sync::{LazyLock, OnceLock};

use crate::style::keys::parse_decimal;
use row::parse;
use test::{Test, clause};

/// `library_keys.tsv`, deflated by `build.rs`.
static PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/library-keys.bin"));

/// The table's text, read from its pack the first time it is asked for.
static TABLE: LazyLock<String> = LazyLock::new(|| {
    let mut text = String::new();
    let read = flate2::read::DeflateDecoder::new(PACK).take(MAX_TABLE_BYTES).read_to_string(&mut text);
    read.map(|_| text).unwrap_or_default()
});

/// The most bytes the table is read to: it is about 48 KB.
const MAX_TABLE_BYTES: u64 = 1024 * 1024;

/// The marks a library shape that is to be drawn as a master carries until the engine's step after the read (S-R50) makes it the master's instance and removes them, as `User` rows
/// of these names (not `drawio_` names: they are no warning class and no name a file keeps): its master's id, how many connection rows the style gave it of its own (`standard` for the four every shape has, else the number of the points it lists), and whether its label is in
/// its box (the master's text block is then to show) or has a place of its own.
pub const MARK_MASTER: &str = "library_master";
/// See [`MARK_MASTER`].
pub const MARK_POINTS: &str = "library_master_points";
/// The value of [`MARK_POINTS`] for the four standard rows.
pub const MARK_STANDARD_POINTS: &str = "standard";
/// See [`MARK_MASTER`].
pub const MARK_TEXT: &str = "library_master_text";
/// The value of [`MARK_TEXT`] for a label in its box.
pub const MARK_TEXT_INSIDE: &str = "inside";
/// The value of [`MARK_TEXT`] for a label that has a place of its own (outside the box, or turned).
pub const MARK_TEXT_OWN: &str = "own";
/// See [`MARK_MASTER`]: the row, holding `1`, of a shape that draws no words of its own in draw.io, whose master has a form without them.
pub const MARK_UNLABELLED: &str = "library_master_unlabelled";
/// The draw.io name of the Kubernetes palette's icon that may or may not draw words, by [`LABEL_KEY`].
pub const KUBERNETES_ICON: &str = "mxgraph.kubernetes.icon2";
/// The key by which [`KUBERNETES_ICON`] draws the set's short name in the picture: on unless it is absent or off.
pub const LABEL_KEY: &str = "kubernetesLabel";

/// The `User` row of a block arrow: the values of its style that drew it, as `arrow_values` writes them. A save writes them for one that stays a box. A `static`: every public constant of
/// this crate that begins `drawio_` is the name of a class of warning.
pub static ARROW_VALUES_ROW: &str = "drawio_arrow_values";

/// The names of the block arrows begin so.
const BLOCK_ARROWS: &str = "mxgraph.arrows2.";

/// The names of the flowchart annotations begin so.
const ANNOTATIONS: &str = "mxgraph.flowchart.annotation_";

/// The `User` row of a shape that was opened turned by its `direction`: `south`, `west` or `north`, the direction its frame is turned by. A `static`: every public constant of this
/// crate that begins `drawio_` is the name of a class of warning.
pub static TURNED_ROW: &str = "drawio_turned";

/// The `User` row of a stand-in that `direction` turns in draw.io and that keeps it in none of the rows above, and of an outline draw.io draws itself that it turns in its box (M-KEEP):
/// `south`, `west` or `north`. A `static`, as [`TURNED_ROW`] is.
pub static DIRECTION_ROW: &str = "drawio_direction";

/// The `User` row of a shape whose style names a `perimeter` other than the one of the outline it is written by (M-KEEP, S-R63). A `static`, as [`TURNED_ROW`] is.
pub static PERIMETER_ROW: &str = "drawio_perimeter";

/// The `User` row of a connector whose style grows the boxes its ends meet: `key=value` for each of `perimeterSpacing`, `sourcePerimeterSpacing` and `targetPerimeterSpacing`, joined by
/// `;` (M-KEEP, S-R63). A `static`, as [`TURNED_ROW`] is.
pub static SPACING_ROW: &str = "drawio_spacing";

/// The `User` row, `0`, of a shape whose `direction` turns its drawing and not its fixed points (`anchorPointDirection=0`; M-KEEP). A `static`, as [`TURNED_ROW`] is.
pub static ANCHOR_ROW: &str = "drawio_anchor_direction";

/// The keys of a block arrow's style that such a box keeps, in the order a save writes them.
const ARROW_KEYS: [&str; 3] = ["direction", "dy", "notch"];

/// The keys of a connector's style that its stand-in keeps, in the order a save writes them.
const WIDTH_KEYS: [&str; 3] = ["width", "startWidth", "endWidth"];

/// The `User` row of a BPMN or C4 shape that keeps values of its style for the save (`box_values`). A `static`, as [`ARROW_VALUES_ROW`] is.
pub static VALUES_ROW: &str = "drawio_library_values";

/// The condition every style meets.
const ANY: &str = "any";

/// The condition of a row that every `direction` meets and that turns the master by it.
const TURNS: &str = "turns";

/// The rows, in the file's order, and an index of them by key.
struct Table {
    rows: Vec<Row>,
    by_key: HashMap<&'static str, Vec<usize>>,
}

/// Whether a `User` row named `name` is one of the marks ([`MARK_MASTER`] and the rest), which the step that reads them takes off.
pub fn is_mark(name: &str) -> bool {
    matches!(name, MARK_MASTER | MARK_POINTS | MARK_TEXT | MARK_UNLABELLED)
}

/// Whether `value` is one a style may hold for the key `key` of [`ARROW_KEYS`]: one of the four directions, or a number written in digits.
fn is_arrow_value(key: &str, value: &str) -> bool {
    match key {
        "direction" => matches!(value, "east" | "west" | "north" | "south"),
        _ => parse_decimal(value).is_some() && value.bytes().all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b)),
    }
}

/// What a box of the shape name `shape` keeps of its style, when it is a block arrow: `key=value` for each of `direction`, `dy` and `notch` that `value` gives a usable value of, joined
/// by `;`. `None` for a shape of another library, and for an arrow whose style sets none of them.
pub(crate) fn arrow_values<'s>(shape: &str, value: impl Fn(&str) -> Option<&'s str>) -> Option<String> {
    if !shape.starts_with(BLOCK_ARROWS) {
        return None;
    }
    let kept: Vec<String> = ARROW_KEYS.iter().filter_map(|key| value(key).filter(|v| is_arrow_value(key, v)).map(|v| format!("{key}={v}"))).collect();
    (!kept.is_empty()).then(|| kept.join(";"))
}

/// The keys and values of `kept`, a text `arrow_values` wrote, that may be written into a style. A drawing's file holds the text, so each is checked again, and nothing but these
/// keys with such values comes out of it.
pub fn arrow_values_of(kept: &str) -> impl Iterator<Item = (&'static str, &str)> {
    ARROW_KEYS.into_iter().filter_map(move |key| {
        let value = value_in(kept, key)?;
        is_arrow_value(key, value).then_some((key, value))
    })
}

/// What a connector of a shape other than draw.io's own `connector` keeps of its style beside its name (M-KEEP): `key=value` for each of `width`, `startWidth` and `endWidth` that
/// `value` gives a number, joined by `;`. `None` when it gives none.
pub(crate) fn connector_values<'s>(value: impl Fn(&str) -> Option<&'s str>) -> Option<String> {
    let kept: Vec<String> = WIDTH_KEYS.iter().filter_map(|key| value(key).filter(|v| is_arrow_value(key, v)).map(|v| format!("{key}={v}"))).collect();
    (!kept.is_empty()).then(|| kept.join(";"))
}

/// The keys and numbers of `kept`, a text `connector_values` wrote, that may be written into a style, each checked again, as [`arrow_values_of`] checks a block arrow's.
pub fn connector_values_of(kept: &str) -> impl Iterator<Item = (&'static str, &str)> {
    WIDTH_KEYS.into_iter().filter_map(move |key| {
        let value = value_in(kept, key)?;
        is_arrow_value(key, value).then_some((key, value))
    })
}

/// The value the text `kept`, `key=value` pairs joined by `;`, gives `key`.
fn value_in<'k>(kept: &'k str, key: &str) -> Option<&'k str> {
    kept.split(';').find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='))
}

/// The clauses of a condition, none for `any`; `None` for a text that is no condition.
fn clauses(when: &'static str) -> Option<Vec<(&'static str, Test)>> {
    if when == ANY || when == TURNS {
        return Some(Vec::new());
    }
    when.split(';').map(clause).collect()
}

/// What a style that does not set the key `name` gives it: draw.io's own value.
fn default_of(name: &str) -> &'static str {
    match name {
        "direction" => "east",
        "notch" => "0",
        "dy" => "0.6",
        _ => "",
    }
}

/// The table, parsed on the first use. A line that is not a row (blank, with fewer than three columns, of a kind or with a condition this build does not know) is left out, and so is a
/// row of a name that has a row with no condition already: it would never be chosen.
fn table() -> &'static Table {
    static PARSED: OnceLock<Table> = OnceLock::new();
    PARSED.get_or_init(|| parse(&TABLE))
}

/// The rows of the key that names a shape that draw.io names `shape`, with the icon it names by `icon` (`resIcon`, `prIcon` or `grIcon`), if it has one, in the file's order:
/// `shape|icon` first, then the icon alone when it is itself a library name, then `shape`, **exactly as written**: `mxgraph.Flowchart.Decision` is no row, as in draw.io.
pub fn rows_of(shape: &str, icon: Option<&str>) -> impl Iterator<Item = &'static Row> + use<> {
    fn of(table: &'static Table, key: &str) -> Option<&'static Vec<usize>> {
        table.by_key.get(key)
    }
    let table = table();
    let found = icon
        .and_then(|icon| of(table, &format!("{shape}|{icon}")).or_else(|| icon.starts_with("mxgraph.").then(|| of(table, icon)).flatten()))
        .or_else(|| of(table, shape));
    found.into_iter().flatten().filter_map(move |at| table.rows.get(*at))
}

/// The first row of the key that names the shape ([`rows_of`]): whether the name has a row at all, whatever its style says.
pub fn find(shape: &str, icon: Option<&str>) -> Option<&'static Row> {
    rows_of(shape, icon).next()
}

/// The row that draws a cell: the first row of its key whose condition the style meets. `value` gives what the style sets for a key (`direction`, `dy`, `notch`), or
/// `None` for a key it does not set; each key is asked for once. `None` when the name has no row or none is met: the shape is the stand-in.
pub fn choose<'s>(shape: &str, icon: Option<&str>, value: impl Fn(&str) -> Option<&'s str>) -> Option<&'static Row> {
    let mut asked: Vec<(&'static str, &'s str)> = Vec::new();
    let mut read = |name: &'static str| -> &'s str {
        if let Some(&(_, held)) = asked.iter().find(|(key, _)| *key == name) {
            return held;
        }
        let held = value(name).unwrap_or_else(|| default_of(name));
        asked.push((name, held));
        held
    };
    rows_of(shape, icon).find(|row| clauses(row.condition()).is_some_and(|all| all.into_iter().all(|(name, test)| test.meets(read(name)))))
}

/// The library part of a shape name, `mxgraph.<library>`, for a name of the form `mxgraph.<library>.<shape>`; `None` for any other name.
pub fn library_of(name: &str) -> Option<&str> {
    let rest = name.strip_prefix("mxgraph.")?;
    let (library, shape) = rest.split_once('.')?;
    if library.is_empty() || shape.is_empty() {
        return None;
    }
    name.get(.."mxgraph.".len() + library.len())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/figures/library/tests.rs"]
mod tests;
