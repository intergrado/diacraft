//! The forest of a page: who is whose parent after the ids are known, and what the walk found.

use super::{CYCLE, Cell, CellId, DEEP, NONE, NORMAL, at};

/// The forest of a page: who is whose parent after the ids are known, and what the walk found.
pub(super) struct Forest {
    /// The parent of each cell: its index, or [`NONE`] for the root, the orphans and the cells of cycles (cut).
    parent: Vec<u32>,
    /// How each cell came to be an orphan or moved ([`MISSING`](super::MISSING), [`CYCLE`], [`DEEP`]).
    pub(super) how: Vec<u8>,
    /// The first child of each cell and the next sibling of each cell, in document order, of the parents after the cuts.
    pub(super) first: Vec<u32>,
    next: Vec<u32>,
    /// The level of each cell below its layer (a layer 0), or [`NONE`] for a cell the walk did not reach.
    pub(super) level: Vec<u32>,
    /// The cells reached, each after its parent.
    pub(super) order: Vec<u32>,
}

impl Forest {
    pub(super) fn new(parent: Vec<u32>) -> Forest {
        let n = parent.len();
        Forest { parent, how: vec![NORMAL; n], first: vec![NONE; n], next: vec![NONE; n], level: vec![NONE; n], order: Vec::new() }
    }

    pub(super) fn parent_of(&self, i: usize) -> Option<usize> {
        self.parent.get(i).copied().filter(|p| *p != NONE).map(|p| p as usize)
    }

    /// Cuts every cycle of parents, once: each cell of a cycle loses its parent and is marked [`CYCLE`]. Each cell is on the path of one walk at most, so the work is `n`.
    pub(super) fn cut_cycles(&mut self) {
        let n = self.parent.len();
        let mut state = vec![0u8; n];
        let mut path: Vec<usize> = Vec::new();
        for start in 0..n {
            if state.get(start) != Some(&0) {
                continue;
            }
            path.clear();
            let mut cur = start;
            loop {
                match state.get(cur).copied() {
                    Some(0) => {
                        if let Some(s) = state.get_mut(cur) {
                            *s = 1;
                        }
                        path.push(cur);
                        match self.parent_of(cur) {
                            Some(p) => cur = p,
                            None => break,
                        }
                    }
                    Some(1) => {
                        let from = path.iter().rposition(|m| *m == cur).unwrap_or(0);
                        for &m in path.get(from..).unwrap_or(&[]) {
                            if let Some(p) = self.parent.get_mut(m) {
                                *p = NONE;
                            }
                            if let Some(h) = self.how.get_mut(m) {
                                *h = CYCLE;
                            }
                        }
                        break;
                    }
                    _ => break,
                }
            }
            for &m in &path {
                if let Some(s) = state.get_mut(m) {
                    *s = 2;
                }
            }
        }
    }

    /// The root: of the cells with no parent, the one whose id is `0`, else the first that is neither a vertex nor an edge, else the first.
    pub(super) fn pick_root(&self, cells: &[Cell]) -> Option<usize> {
        let (mut zero, mut plain, mut first) = (None, None, None);
        for (i, c) in cells.iter().enumerate() {
            if self.parent_of(i).is_some() {
                continue;
            }
            first.get_or_insert(i);
            if zero.is_none() && c.id == "0" && !c.renamed {
                zero = Some(i);
            }
            if plain.is_none() && !c.vertex && !c.edge {
                plain = Some(i);
            }
        }
        zero.or(plain).or(first)
    }

    /// The lists of first child and next sibling, in document order, of the parents as they are: one pass from the last cell to the first.
    pub(super) fn link_children(&mut self) {
        for i in (0..self.parent.len()).rev() {
            let Some(p) = self.parent_of(i) else { continue };
            let head = self.first.get(p).copied().unwrap_or(NONE);
            if let Some(n) = self.next.get_mut(i) {
                *n = head;
            }
            if let Some(f) = self.first.get_mut(p) {
                *f = at(i);
            }
        }
    }

    /// The walk from the root down, each cell once, by an explicit stack: the level of each cell below its layer, and the cells whose level passes `cap`, which begin again at level 1
    /// (they are moved to the first layer). The orphans, when there is a layer to take them, are walked from level 1. A cell never reached is left out.
    pub(super) fn walk(&mut self, root: usize, orphans: &[usize], cap: u32) {
        let mut stack: Vec<usize> = Vec::new();
        for &o in orphans {
            if let Some(l) = self.level.get_mut(o) {
                *l = 1;
            }
            stack.push(o);
        }
        if let Some(l) = self.level.get_mut(root) {
            *l = 0;
        }
        stack.push(root);
        while let Some(i) = stack.pop() {
            self.order.push(at(i));
            let level = self.level.get(i).copied().unwrap_or(NONE);
            let mut c = self.first.get(i).copied().unwrap_or(NONE);
            while c != NONE {
                let ci = c as usize;
                let mut l = if i == root { 0 } else { level.saturating_add(1) };
                if l > cap {
                    l = 1;
                    if let Some(h) = self.how.get_mut(ci) {
                        *h = DEEP;
                    }
                }
                if let Some(slot) = self.level.get_mut(ci) {
                    *slot = l;
                }
                stack.push(ci);
                c = self.next.get(ci).copied().unwrap_or(NONE);
            }
        }
    }

    /// Gives each run of the root's children that `drawn` picks a node of its own, a child of the root in the run's place, and hangs the run from it: the run's cells go one level down, and the
    /// root's other children stay where they were. The new nodes are the indices from the old length of the forest on, in the order of their runs; their number is returned. The lists of
    /// children are those of [`Forest::link_children`], but the root's, which keeps the order of its old children.
    pub(super) fn add_layers(&mut self, root: usize, drawn: impl Fn(usize) -> bool) -> usize {
        let mut kids = Vec::new();
        let mut c = self.first.get(root).copied().unwrap_or(NONE);
        while c != NONE {
            kids.push(c as usize);
            c = self.next.get(c as usize).copied().unwrap_or(NONE);
        }
        if !kids.iter().any(|&k| drawn(k)) {
            return 0;
        }
        let (mut top, mut run, mut made) = (Vec::new(), None, 0);
        for k in kids {
            if !drawn(k) {
                run = None;
                top.push(k);
                continue;
            }
            let layer = *run.get_or_insert_with(|| {
                made += 1;
                let node = self.push(root);
                top.push(node);
                node
            });
            if let Some(p) = self.parent.get_mut(k) {
                *p = at(layer);
            }
        }
        self.first.fill(NONE);
        self.next.fill(NONE);
        self.link_children();
        self.chain(root, &top);
        made
    }

    /// A new node, a child of `parent`, with no child of its own; its index.
    fn push(&mut self, parent: usize) -> usize {
        self.parent.push(at(parent));
        self.how.push(NORMAL);
        self.first.push(NONE);
        self.next.push(NONE);
        self.level.push(NONE);
        self.parent.len() - 1
    }

    /// The children of `parent` are `kids`, in this order.
    fn chain(&mut self, parent: usize, kids: &[usize]) {
        let mut after = NONE;
        for &k in kids.iter().rev() {
            if let Some(n) = self.next.get_mut(k) {
                *n = after;
            }
            after = at(k);
        }
        if let Some(f) = self.first.get_mut(parent) {
            *f = after;
        }
    }

    /// The lists of children after the moves, as one array and the start of each list: a cell's own children in the order of its chain (the file's, but for the place of a made layer among
    /// the root's), then the cells that were moved to it, in document order.
    pub(super) fn child_lists(&self, root: usize, layer: Option<usize>) -> (Vec<u32>, Vec<CellId>) {
        let n = self.parent.len();
        let mut start = vec![0u32; n + 1];
        let kids = |i: usize| i != root && self.reached(i);
        for i in (0..n).filter(|i| kids(*i)) {
            if let Some(p) = self.final_parent(i, layer)
                && let Some(s) = start.get_mut(p + 1)
            {
                *s += 1;
            }
        }
        for i in 0..n {
            let before = start.get(i).copied().unwrap_or(0);
            if let Some(s) = start.get_mut(i + 1) {
                *s += before;
            }
        }
        let mut fill: Vec<u32> = start.clone();
        let mut list = vec![CellId(0); start.get(n).copied().unwrap_or(0) as usize];
        let mut put = |p: usize, i: usize| {
            let Some(id) = CellId::at(i) else { return };
            let Some(slot_at) = fill.get_mut(p) else { return };
            if let Some(slot) = list.get_mut(*slot_at as usize) {
                *slot = id;
            }
            *slot_at += 1;
        };
        for p in 0..n {
            let mut c = self.first.get(p).copied().unwrap_or(NONE);
            while c != NONE {
                let i = c as usize;
                if kids(i) && !self.moved(i) {
                    put(p, i);
                }
                c = self.next.get(i).copied().unwrap_or(NONE);
            }
        }
        for i in (0..n).filter(|i| kids(*i) && self.moved(*i)) {
            if let Some(p) = self.final_parent(i, layer) {
                put(p, i);
            }
        }
        (start, list)
    }

    /// Whether the walk reached the cell.
    pub(super) fn reached(&self, i: usize) -> bool {
        self.level.get(i).is_some_and(|l| *l != NONE)
    }

    /// Whether the cell was moved to the first layer: an orphan, a cell of a cycle, or a cell below the cap.
    pub(super) fn moved(&self, i: usize) -> bool {
        self.how.get(i).is_some_and(|h| *h != NORMAL)
    }

    /// The parent of a cell after the moves: the first layer for a moved cell, else the one it names.
    pub(super) fn final_parent(&self, i: usize, layer: Option<usize>) -> Option<usize> {
        if self.moved(i) { layer } else { self.parent_of(i) }
    }
}
