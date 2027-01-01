//! The walk that opens and closes the lists round the lines of a text, from one line to the next, so that each stands in the lists it wants.
//!
//! The lists of the file are kept while the lines want them: the first time one is opened it is the file's own, and one that is opened again after a line left it goes on under a tag of its own.
//! What stood between two lines of the file is put at its place among them. Nothing is written here: the walk gives what stands between two lines as events, in order, and every element
//! it opens it closes.

use std::collections::HashMap;
use std::rc::Rc;

use super::new_list::NewList;
use super::tree::{Beside, Kind, ListTree, Piece};

/// The lists that a line is written in.
#[derive(Clone, Debug, Default)]
pub(in crate::write::paragraphs::text) struct Want {
    /// The innermost element of the file's lists that stays round it: an item, a header or, for a new item, a list.
    pub(in crate::write::paragraphs::text) base: Option<usize>,
    pub(in crate::write::paragraphs::text) own: Own,
}

/// What a save puts round a line inside the lists of the file that stay.
#[derive(Clone, Debug, Default)]
pub(in crate::write::paragraphs::text) enum Own {
    #[default]
    Nothing,
    /// A new item of the list.
    Item,
    /// An item of a new list.
    List(Rc<NewList>),
}

/// What stands between two lines, in order.
#[derive(Clone, Debug)]
pub(in crate::write::paragraphs::text) enum Event {
    /// The file's own start tag, the first time.
    Open(usize),
    /// The start tag of an element that goes on after a line left it.
    Again(usize),
    Close(usize),
    Beside(Beside),
    /// What stood in an element that is not open here.
    Moved(Beside),
    OpenItem,
    CloseItem,
    OpenList(Rc<NewList>),
    CloseList(Rc<NewList>),
    /// A paragraph that is put in.
    Line(String),
}

/// An element that is open.
#[derive(Debug)]
enum Elem {
    File(usize),
    Item,
    List(Rc<NewList>),
}

/// The walk over the lines of one list of the file. See the [module documentation](self).
pub(in crate::write::paragraphs::text) struct Walk {
    pub(in crate::write::paragraphs::text) tree: Rc<ListTree>,
    open: Vec<Elem>,
    /// The elements of the file that were opened, whether they are open or not.
    opened: Vec<bool>,
    /// What stood in an element that is opened for the line about to be written, until it is.
    waiting: HashMap<usize, Vec<Beside>>,
    /// The number of the paragraph of the file up to which the pieces between the paragraphs were taken.
    taken: usize,
    /// What stands between the line written last and the next, and the pieces the file has there.
    pub(in crate::write::paragraphs::text) events: Vec<Event>,
    pieces: Vec<Piece>,
    /// Lines of the file there are taken out.
    pub(in crate::write::paragraphs::text) removed: bool,
    /// Where the bytes that the events stand for begin.
    pub(in crate::write::paragraphs::text) from: usize,
}

impl Walk {
    pub(in crate::write::paragraphs::text) fn new(tree: Rc<ListTree>) -> Walk {
        Walk {
            open: Vec::new(),
            opened: vec![false; tree.nodes.len()],
            waiting: HashMap::new(),
            taken: tree.paragraphs().0,
            events: Vec::new(),
            pieces: Vec::new(),
            removed: false,
            from: tree.span.0,
            tree,
        }
    }

    /// Takes what stands in the file before the paragraph numbered `para`, after what was taken: each thing beside the lines is put at its place, before the line that wants `want` (`None` at the
    /// end of the list).
    pub(in crate::write::paragraphs::text) fn take(&mut self, para: usize, want: Option<&Want>) {
        while self.taken <= para {
            let tree = Rc::clone(&self.tree);
            for piece in tree.gap(self.taken) {
                self.pieces.push(*piece);
                if let Piece::Beside(beside) = piece {
                    self.beside(*beside, want);
                }
            }
            self.taken = self.taken.saturating_add(1);
        }
    }

    /// Opens and closes the lists between the line written last and the next, which stands in `want`.
    pub(in crate::write::paragraphs::text) fn go_to(&mut self, want: &Want) {
        let mut to_open: Vec<usize> = Vec::new();
        let mut node = want.base;
        while let Some(here) = node.filter(|here| !self.holds(*here)) {
            to_open.push(here);
            node = self.tree.parent(here);
        }
        let mut keep = node.map_or(0, |here| self.tree.depth(here).saturating_add(1));
        if let Own::List(list) = &want.own
            && to_open.is_empty()
            && matches!(self.open.get(keep), Some(Elem::List(open)) if open == list)
        {
            // The line before it stands in the same new list.
            keep = keep.saturating_add(1);
        }
        self.close_to(keep);
        if let Some(here) = node {
            self.put_waiting(here);
        }
        for here in to_open.into_iter().rev() {
            let again = self.opened.get_mut(here).is_none_or(|opened| std::mem::replace(opened, true));
            self.events.push(if again { Event::Again(here) } else { Event::Open(here) });
            self.open.push(Elem::File(here));
            self.put_waiting(here);
        }
        match &want.own {
            Own::Nothing => {}
            Own::Item => self.open_item(),
            Own::List(list) => {
                if !matches!(self.open.last(), Some(Elem::List(_))) {
                    self.events.push(Event::OpenList(Rc::clone(list)));
                    self.open.push(Elem::List(Rc::clone(list)));
                }
                self.open_item();
            }
        }
    }

    /// Closes every list that is open, after what the file has behind its last line.
    pub(in crate::write::paragraphs::text) fn finish(&mut self) {
        self.take(self.tree.paragraphs().1, None);
        self.close_to(0);
    }

    /// Whether the events are what the file has there.
    pub(in crate::write::paragraphs::text) fn is_as_the_file(&self) -> bool {
        let same = |(event, piece): (&Event, &Piece)| match (event, piece) {
            (Event::Open(a), Piece::Open(b)) | (Event::Close(a), Piece::Close(b)) => a == b,
            (Event::Beside(a), Piece::Beside(b)) => a == b,
            _ => false,
        };
        !self.removed && self.events.len() == self.pieces.len() && self.events.iter().zip(&self.pieces).all(same)
    }

    /// The line at whose end the bytes at `from` begin is written, and so is what stood before it.
    pub(in crate::write::paragraphs::text) fn written(&mut self, from: usize) {
        self.events.clear();
        self.pieces.clear();
        self.removed = false;
        self.from = from;
    }

    /// Whether the element `node` of the file is open. A line put in between two lines of one item is an item of its own that holds what followed it in the old one, so a new item stands for the item
    /// that it cut, unless the item's tag declares a prefix.
    fn holds(&self, node: usize) -> bool {
        let depth = self.tree.depth(node);
        match self.open.get(depth) {
            Some(Elem::File(open)) => *open == node,
            Some(Elem::Item) => {
                let cut = self.opened.get(node).copied().unwrap_or(false) && self.tree.kind(node) == Some(Kind::Item);
                let list = depth.checked_sub(1).and_then(|above| self.open.get(above));
                cut && !self.tree.nodes.get(node).is_some_and(|node| node.declares)
                    && matches!((list, self.tree.parent(node)), (Some(Elem::File(open)), Some(list)) if *open == list)
            }
            _ => false,
        }
    }

    fn open_item(&mut self) {
        self.events.push(Event::OpenItem);
        self.open.push(Elem::Item);
    }

    /// Closes the elements open until `keep` are left.
    fn close_to(&mut self, keep: usize) {
        while self.open.len() > keep {
            match self.open.pop() {
                Some(Elem::File(node)) => self.events.push(Event::Close(node)),
                Some(Elem::Item) => self.events.push(Event::CloseItem),
                Some(Elem::List(list)) => self.events.push(Event::CloseList(list)),
                None => {}
            }
        }
    }

    /// Puts `beside` where it stands: in its element when that is open, or when it is opened for the line that wants `want`; and else right here. An item stands in the new list that is open here, or
    /// else in its own, which goes on for it: one that holds nothing is left out.
    fn beside(&mut self, beside: Beside, want: Option<&Want>) {
        if self.holds(beside.holder) {
            self.close_to(self.tree.depth(beside.holder).saturating_add(1));
            self.events.push(Event::Beside(beside));
            return;
        }
        if want.is_some_and(|want| self.tree.is_round(beside.holder, want.base)) {
            self.waiting.entry(beside.holder).or_default().push(beside);
            return;
        }
        if beside.item {
            let items = self.open.len().saturating_sub(1);
            if !matches!(self.open.get(items.saturating_sub(1)..), Some([Elem::List(_), Elem::Item])) {
                if beside.holds {
                    self.go_to(&Want { base: Some(beside.holder), own: Own::Nothing });
                    self.events.push(Event::Beside(beside));
                }
                return;
            }
            self.close_to(items);
        }
        self.events.push(Event::Moved(beside));
    }

    fn put_waiting(&mut self, node: usize) {
        for beside in self.waiting.remove(&node).unwrap_or_default() {
            self.events.push(Event::Beside(beside));
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/paragraphs/text/lists/walk/tests.rs"]
mod tests;
