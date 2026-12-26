//! What holds the shapes that connectors are glued to.

use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

use crate::draw::Problem;
use crate::draw::container::lists::Role;
use crate::draw::container::membership::Graph;
use crate::draw::container::page::{Page, Unique};

/// The containers that hold a shape at any depth, each shape walked up from once: a shape may have thousands of connectors.
#[derive(Default)]
pub(super) struct Above(HashMap<u32, Rc<Vec<u32>>>);

impl Above {
    /// The containers that hold both of `ends`, the innermost first.
    pub(super) fn of_both(&mut self, page: &Page<'_>, graph: &mut Graph, ends: [u32; 2]) -> Result<Vec<u32>, Problem> {
        let [begin, end] = ends;
        let (of_begin, of_end) = (self.of(page, graph, begin)?, self.of(page, graph, end)?);
        page.work.charge(of_begin.len().saturating_add(of_end.len()) / 8)?;
        let of_end: HashSet<u32> = of_end.iter().copied().collect();
        Ok(of_begin.iter().copied().filter(|holder| of_end.contains(holder)).collect())
    }

    /// The containers that hold the shape `id`: those it names, those on whose edge it stands and its list, then those that hold these, each once. The frame of a flowchart or a pool and its list
    /// of phases are walked through and hold no connector.
    fn of(&mut self, page: &Page<'_>, graph: &mut Graph, id: u32) -> Result<Rc<Vec<u32>>, Problem> {
        if let Some(known) = self.0.get(&id) {
            return Ok(Rc::clone(known));
        }
        let mut met = Unique::new();
        let mut queue = VecDeque::from([id]);
        while let Some(next) = queue.pop_front() {
            for holder in graph.near(page, next, false)? {
                page.work.charge(1)?;
                if holder != id && met.push(holder) {
                    queue.push_back(holder);
                }
            }
        }
        let mut found = Vec::new();
        for holder in met.into_vec() {
            if !matches!(page.candidate(holder)?.role, Role::Frame | Role::Phases) {
                found.push(holder);
            }
        }
        let found = Rc::new(found);
        self.0.insert(id, Rc::clone(&found));
        Ok(found)
    }
}
