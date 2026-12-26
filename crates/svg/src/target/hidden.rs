//! The shapes a layer hides, for a file that writes them and does not draw them (`<g display="none">`). Their bytes are counted apart:
//! they are the first given up when the file would pass its bytes, so that what is drawn keeps the room.

use std::collections::HashSet;
use std::fmt::Write as _;

use kurbo::Rect;

use super::{Open, SvgTarget};

/// The tags a hidden shape is written between.
const OPENS: &str = "<g display=\"none\">\n";
const CLOSES: &str = "</g>\n";

/// The hidden shapes of one file.
#[derive(Default)]
pub(super) struct Hidden {
    /// Whether the walk is asked for them.
    pub(super) asked: bool,
    /// The page in the file's units while a hidden shape is written, which it is looked for in.
    pub(super) page: Option<Rect>,
    kept: Vec<Kept>,
    /// The bytes of the shapes kept and of the one being written.
    bytes: usize,
    /// Whether the shape being written has written anything.
    wrote: bool,
    /// The file has no room for hidden shapes any more.
    full: bool,
    /// The shapes left out for want of room.
    dropped: usize,
}

/// A hidden shape that is finished: where it goes in the body, its group and the definitions it made.
struct Kept {
    at: usize,
    group: String,
    defs: String,
}

/// How many shapes a layer hides the file holds, and how many it had no room for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct HiddenTotals {
    pub(crate) written: usize,
    pub(crate) dropped: usize,
}

/// A finished file, the shapes whose link was left out, and what of the hidden shapes it holds.
pub(super) type Finished = (String, HashSet<(u32, u32)>, HiddenTotals);

impl Hidden {
    pub(super) fn bytes(&self) -> usize {
        self.bytes
    }

    /// Counts `len` more bytes of the shape being written, which has `room` bytes for all hidden shapes; `false` says that they are not
    /// written.
    pub(super) fn hold(&mut self, len: usize, room: usize) -> bool {
        self.wrote |= len > 0;
        if !self.full && self.bytes.saturating_add(len) > room {
            self.give_up();
        }
        if !self.full {
            self.bytes = self.bytes.saturating_add(len);
        }
        !self.full
    }

    /// Takes back `len` bytes of the shape being written, which it put aside to write them again around what holds them.
    pub(super) fn release(&mut self, len: usize) {
        self.bytes = self.bytes.saturating_sub(len);
    }

    /// Leaves out every hidden shape, and every one that comes.
    pub(super) fn give_up(&mut self) {
        self.dropped = self.dropped.saturating_add(self.kept.len());
        self.kept = Vec::new();
        self.bytes = 0;
        self.full = true;
    }

    /// The shape being written is finished: it is kept where the body now ends, or counted among those left out.
    fn finish_shape(&mut self, at: usize, content: String, defs: String) {
        if !self.wrote {
            return;
        }
        if self.full {
            self.dropped = self.dropped.saturating_add(1);
        } else {
            self.kept.push(Kept { at, group: format!("{OPENS}{content}{CLOSES}"), defs });
        }
    }

    pub(super) fn totals(&self) -> HiddenTotals {
        HiddenTotals { written: self.kept.len(), dropped: self.dropped }
    }

    /// The definitions of the hidden shapes.
    pub(super) fn has_defs(&self) -> bool {
        self.kept.iter().any(|k| !k.defs.is_empty())
    }

    pub(super) fn write_defs(&self, out: &mut String) {
        for kept in &self.kept {
            out.push_str(&kept.defs);
        }
    }

    /// The body with each hidden shape in its place.
    pub(super) fn write_body(&self, body: &str, out: &mut String) {
        let mut from = 0;
        for kept in &self.kept {
            let at = kept.at.clamp(from, body.len());
            let _ = out.write_str(body.get(from..at).unwrap_or_default()); // Writing to a String does not fail.
            out.push_str(&kept.group);
            from = at;
        }
        out.push_str(body.get(from..).unwrap_or_default());
    }
}

impl SvgTarget {
    /// Writes what follows into a body and definitions of its own, as a shape a layer hides.
    pub(super) fn open_hidden(&mut self) {
        let body = std::mem::take(&mut self.body);
        let defs = std::mem::take(&mut self.defs);
        self.hidden.wrote = false;
        let _ = self.hidden.hold(OPENS.len() + CLOSES.len(), self.cap.saturating_sub(self.bytes));
        self.hidden.wrote = false;
        self.open.push(Open::Hidden { body, defs });
    }

    /// Puts the hidden shape aside and takes the body and definitions back as they were before it.
    pub(super) fn close_hidden(&mut self, body: String, defs: String) {
        let content = std::mem::replace(&mut self.body, body);
        let made = std::mem::replace(&mut self.defs, defs);
        if !self.hidden.wrote {
            self.hidden.release(OPENS.len() + CLOSES.len());
        }
        self.hidden.finish_shape(self.body.len(), content, made);
    }
}
