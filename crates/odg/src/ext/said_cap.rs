//! **The cap the writer says of a shape that holds none** (5). A line that names no cap has flat ends for a reader, so the cap is named, and the reader makes a `LineCap` cell of
//! it. This is the one rule for it:
//!
//! - **By whom.** The writer of an element's own style alone (`Editor::say_cap`). A cap the shape holds, and one its file named, is no matter of this rule.
//! - **When.** For every new shape. For a shape that a reader made, or a copy of one, only where it holds no cap and shows its ends: a line, or a dashed outline ([`is_said_again`]). Its data keeps
//!   the cap out of its cells, or its line was given a pattern after it was read. Any other keeps what its file named.
//! - **Where.** Before the corner form (`draw:stroke-linejoin`), whoever says that, so that a file read and written again has the same bytes.
//! - **What of it is the shape's.** A cell of the cap would change some shapes ([`is_in_the_way`]). DiaCraft's data then holds the cap's fingerprint with no cell beside it ([`stamp`]), which has the
//!   reader make none ([`take_out`]), and an edit of the shape keeps it there ([`keep`]). A cap that the data itself says, such as a theme's, is stamped anew when an edit has the style name one
//!   ([`follow`]). A cap that another program has changed since is the shape's own.

use diacraft_doc::{Cell, CellName, Shape, Sheet, Value};

use super::fingerprint::{Key, cell_fp};
use super::names::Gone;
use super::payload::Tier2;

/// The cell of a line's cap.
const CAP: &str = "LineCap";

/// What a reader makes of the cap of a shape of the file after an edit of its style.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum CapNow {
    /// The same as before the edit.
    #[default]
    AsBefore,
    /// The cap of this number, which the edit has the style name.
    Said(f64),
    /// Perhaps another than before: the style names none, and the line may be a dash no more.
    Unknown,
}

/// What a reader makes of the line of a shape of the file after an edit of its style, beside the cells that the edit sets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct LineNow {
    pub(crate) cap: CapNow,
    /// The pattern of another program's dash is found by its lengths against the weight and the cap, and the edit sets one of these.
    pub(crate) pattern_is_measured_anew: bool,
}

/// The attribute that holds the fingerprint of the cap.
fn attribute() -> String {
    Key::Cell(CAP.to_owned()).attr()
}

/// Whether a `LineCap` cell more than `shape` holds would change it: it takes its look from a master or a style sheet, which the cell would hide, or it
/// holds attributes or nodes of another file, which is to come back as it was.
fn is_in_the_way(shape: &Shape) -> bool {
    let sheet = &shape.sheet;
    let linked = sheet.links.line.is_some_and(|sheet| sheet != 0);
    let of_another_file = !shape.raw.is_empty() || !shape.passthrough.is_empty() || !sheet.raw.is_empty() || !sheet.passthrough.is_empty();
    shape.master.is_some() || shape.master_shape.is_some() || linked || of_another_file
}

/// Whether the cap of `shape`, which a reader made or which is a copy of such a shape, is said again: the reader gives a shape written as a line (`is_line`), and an outline that is `dashed`, flat ends where
/// no cap is named (4). It gives a connector none, whose cap is said only where the data keeps it out of the cells.
pub(crate) fn is_said_again(shape: &Shape, is_line: bool, dashed: bool) -> bool {
    let cells = &shape.sheet.cells;
    !cells.contains_key(CAP) && (is_line || dashed || cells.contains_key("BeginX") && is_in_the_way(shape))
}

/// Puts the fingerprint of the cap `said` of `shape`, which holds none, into its data `t` where a cell of it would be in the way.
pub(super) fn stamp(t: &mut Tier2, shape: &Shape, said: Option<f64>) {
    let Some(said) = said.filter(|_| is_in_the_way(shape)) else { return };
    let cell = Value::from_number(said).map(Cell::constant);
    t.id = Some(shape.id);
    t.fps.insert(attribute(), cell_fp(CAP, cell.as_ref()).text());
}

/// Keeps the fingerprint of the cap in `t`, the data of the shape of the file `shape` after an edit, where `was`, its data in the file, has it with no cell beside it and the shape holds no cap still.
/// The fingerprints of an edit are made anew for the items it carries, and this one has none.
pub(crate) fn keep(t: &mut Tier2, was: &Tier2, shape: &Shape) {
    let holds_none = !was.cells.contains_key(CAP) && !t.cells.contains_key(CAP) && !shape.sheet.cells.contains_key(CAP);
    if let Some(said) = was.fps.get(&attribute()).filter(|_| holds_none) {
        t.fps.insert(attribute(), said.clone());
    }
}

/// The fingerprints of the line in `t`, the data of the shape after an edit, follow what the style says now, where the data says what the cap and the pattern are: a shape that has them from its theme says so
/// there. With the fingerprint of before, a read would take the data for stale and what the markup says for the shape's own. One that is not known is taken out, and the next save stamps it.
pub(crate) fn follow(t: &mut Tier2, now: LineNow) {
    if now.pattern_is_measured_anew {
        t.fps.remove(&Key::Cell("LinePattern".to_owned()).attr());
    }
    let is_held = t.cells.contains_key(CAP) || t.gone.iter().any(|gone| matches!(gone, Gone::Cell(name) if name.as_str() == CAP));
    if !is_held || now.cap == CapNow::AsBefore {
        return;
    }
    t.fps.remove(&attribute());
    if let CapNow::Said(number) = now.cap
        && let Some(value) = Value::from_number(number)
    {
        t.fps.insert(attribute(), cell_fp(CAP, Some(&Cell::constant(value))).text());
    }
}

/// Takes the cap that the reader made out of `sheet` where the data `t` holds its fingerprint with no cell beside it. A cap that another program has changed since is the shape's own, and stays.
pub(super) fn take_out(t: &Tier2, sheet: &mut Sheet) {
    let said = t.fps.get(&attribute());
    if !t.cells.contains_key(CAP) && said.is_some_and(|said| *said == cell_fp(CAP, sheet.cells.get(CAP)).text()) {
        sheet.cells.remove(&CellName::new(CAP));
    }
}
