//! **The list of the edits of a save**: what its comparison of the drawing with the file found and planned, before a byte is written. Two saves of one drawing that learn what the file holds in two
//! ways are held to the same list.

use std::cell::RefCell;
use std::fmt::Debug;

use super::in_order::in_order;

thread_local! {
    /// The edits of each writing made on this thread while a test asks ([`of`]); `None` when none does.
    static KEPT: RefCell<Option<Vec<Vec<String>>>> = const { RefCell::new(None) };
}

/// The edits of each writing of a save, in lines ([`in_order`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edits(Vec<Vec<String>>);

impl Edits {
    /// How many writings the save compared the drawing for.
    pub fn writings(&self) -> usize {
        self.0.len()
    }
}

/// Runs `save` on this thread: what it gives, and the edits it found.
pub fn of<T>(save: impl FnOnce() -> T) -> (T, Edits) {
    KEPT.with(|kept| *kept.borrow_mut() = Some(Vec::new()));
    let gave = save();
    (gave, Edits(KEPT.with(|kept| kept.borrow_mut().take()).unwrap_or_default()))
}

/// Keeps the edits that one writing of a save found, when a test asks.
pub(crate) fn note(found: &impl Debug) {
    KEPT.with(|kept| {
        if let Some(writings) = kept.borrow_mut().as_mut() {
            writings.push(in_order(found));
        }
    });
}

/// `Ok` when two saves found the same edits in as many writings. Else the first line that is another, with the lines it stands in.
pub fn same(one: &Edits, other: &Edits) -> Result<(), String> {
    if one.writings() != other.writings() {
        return Err(format!("one save made {} writings and the other {}", one.writings(), other.writings()));
    }
    for (at, (a, b)) in one.0.iter().zip(&other.0).enumerate() {
        if let Some(line) = (0..a.len().max(b.len())).find(|i| a.get(*i) != b.get(*i)) {
            let of = |lines: &[String]| lines.get(line).map_or("nothing", |l| l.trim()).to_owned();
            return Err(format!("writing {}, line {}: {} against {}, in {}", at + 1, line + 1, of(a), of(b), around(a, line)));
        }
    }
    Ok(())
}

/// The lines that line `at` of `lines` stands in, the outermost first.
fn around(lines: &[String], at: usize) -> String {
    let depth = |line: &str| line.len() - line.trim_start().len();
    let mut least = lines.get(at).map_or(0, |line| depth(line));
    let mut out: Vec<&str> = Vec::new();
    for line in lines.iter().take(at).rev() {
        if depth(line) < least {
            least = depth(line);
            out.push(line.trim());
        }
    }
    out.reverse();
    out.join(" ")
}
