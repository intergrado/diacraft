//! The rings of groups that hold each other: the strongly connected parts of the graph of a group and the groups that hold it, found by Tarjan's walk without recursion.

use super::Group;
use crate::{ImportError, scene::memory, work::Budget};

/// Where the walk stands. Each list has a place for each group, but `part` and `walk`, which are stacks.
struct Walk {
    /// The order in which a group is reached, from 1; 0 for one not reached yet.
    reached: Vec<usize>,
    /// The first group reached that the walk from a group leads back to.
    low: Vec<usize>,
    /// Whether a group is in a part that is not yet closed.
    open: Vec<bool>,
    /// How many groups deep each group of a closed part stands, 0 for one in a ring.
    depth: Vec<usize>,
    /// The groups of the parts not yet closed.
    part: Vec<usize>,
    /// The path of the walk: a group, and which of the groups that hold it is looked at next.
    walk: Vec<(usize, usize)>,
    count: usize,
}

impl Walk {
    fn new(groups: usize) -> Result<Self, ImportError> {
        Ok(Self {
            reached: filled(groups, 0)?,
            low: filled(groups, 0)?,
            open: filled(groups, false)?,
            depth: filled(groups, 0)?,
            part: Vec::new(),
            walk: Vec::new(),
            count: 0,
        })
    }

    /// Walks from `start` through the groups that hold it, closing each part as the walk leaves it.
    fn walk_from(&mut self, start: usize, groups: &mut [Group], b: &mut Budget<'_>) -> Result<(), ImportError> {
        self.enter(start)?;
        while let Some(&(at, next)) = self.walk.last() {
            b.charge(1, 0)?;
            let holder = groups.get(at).ok_or_else(ImportError::malformed)?.parents.get(next).copied();
            if let Some(holder) = holder {
                if let Some(step) = self.walk.last_mut() {
                    step.1 = next.checked_add(1).ok_or_else(ImportError::limit)?;
                }
                if self.number(holder)? == 0 {
                    self.enter(holder)?;
                } else if self.open.get(holder) == Some(&true) {
                    self.lower(at, self.number(holder)?)?;
                }
            } else {
                self.walk.pop();
                let low = self.low.get(at).copied().ok_or_else(ImportError::malformed)?;
                if let Some(&(below, _)) = self.walk.last() {
                    self.lower(below, low)?;
                }
                if low == self.number(at)? {
                    self.close(at, groups, b)?;
                }
            }
        }
        Ok(())
    }

    fn enter(&mut self, at: usize) -> Result<(), ImportError> {
        self.count = self.count.checked_add(1).ok_or_else(ImportError::limit)?;
        *self.reached.get_mut(at).ok_or_else(ImportError::malformed)? = self.count;
        *self.low.get_mut(at).ok_or_else(ImportError::malformed)? = self.count;
        *self.open.get_mut(at).ok_or_else(ImportError::malformed)? = true;
        self.part.try_reserve(1).map_err(|_| memory())?;
        self.part.push(at);
        self.walk.try_reserve(1).map_err(|_| memory())?;
        self.walk.push((at, 0));
        Ok(())
    }

    fn number(&self, at: usize) -> Result<usize, ImportError> {
        self.reached.get(at).copied().ok_or_else(ImportError::malformed)
    }

    fn lower(&mut self, at: usize, to: usize) -> Result<(), ImportError> {
        let low = self.low.get_mut(at).ok_or_else(ImportError::malformed)?;
        *low = (*low).min(to);
        Ok(())
    }

    /// Closes the part whose first group is `root`. Its groups hold each other when they are more than one, or one that holds itself; they are broken. One that stays stands a
    /// group deeper than the deepest that holds it, and past the depth limit the file is refused.
    fn close(&mut self, root: usize, groups: &mut [Group], b: &mut Budget<'_>) -> Result<(), ImportError> {
        let from = self.part.iter().rposition(|&g| g == root).ok_or_else(ImportError::malformed)?;
        let part = self.part.split_off(from);
        let holds_itself = groups.get(root).is_some_and(|g| g.parents.contains(&root));
        let ring = part.len() > 1 || holds_itself;
        for &member in &part {
            *self.open.get_mut(member).ok_or_else(ImportError::malformed)? = false;
            if ring {
                groups.get_mut(member).ok_or_else(ImportError::malformed)?.broken = true;
            }
        }
        if !ring {
            let holders = &groups.get(root).ok_or_else(ImportError::malformed)?.parents;
            let deepest = holders.iter().filter_map(|&g| self.depth.get(g).copied()).max().unwrap_or(0);
            let depth = deepest.checked_add(1).ok_or_else(ImportError::limit)?;
            if depth > b.limits.max_group_depth.min(64) {
                return Err(ImportError::limit());
            }
            *self.depth.get_mut(root).ok_or_else(ImportError::malformed)? = depth;
        }
        Ok(())
    }
}

/// Every group of a ring is marked broken, so that it is flattened, and the groups that stay refuse the file when they stand deeper in each other than the limit.
pub(super) fn break_rings(groups: &mut [Group], b: &mut Budget<'_>) -> Result<(), ImportError> {
    let size = u64::try_from(groups.len()).map_err(|_| ImportError::limit())?;
    b.charge(size, size.saturating_mul(64))?;
    let mut walk = Walk::new(groups.len())?;
    for start in 0..groups.len() {
        if walk.number(start)? == 0 {
            walk.walk_from(start, groups, b)?;
        }
    }
    Ok(())
}

/// A list of `groups` places, each `value`.
fn filled<T: Clone>(groups: usize, value: T) -> Result<Vec<T>, ImportError> {
    let mut list = Vec::new();
    list.try_reserve_exact(groups).map_err(|_| memory())?;
    list.resize(groups, value);
    Ok(list)
}
