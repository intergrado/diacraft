//! The phases in which the shapes of two lists are paired for a comparison.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use diacraft_doc::{MAX_SHAPE_DEPTH, Master, Owner, ShapeList, SheetRef};
use diacraft_units::Unit;

use super::{Node, PageCx, longest_increasing, master_name, page_cx, unique_of};
use crate::check::meter::Stop;
use crate::diff::sheets::{Mode, ShapePairs, SheetCtx};
use crate::diff::{Kind, Walk};

impl<'d> Walk<'d> {
    /// This drawing's list, in its order; then the shapes only the other drawing holds, in its order.
    pub(super) fn ordered_nodes(
        &self,
        olds: &[usize],
        news: &[usize],
        o2n: &[Option<usize>],
        n2o: &[Option<usize>],
        cx: &mut PageCx<'d>,
        mut node_of: impl FnMut(Option<usize>, Option<usize>, &mut PageCx<'d>) -> Result<Node<'d>, Stop>,
    ) -> Result<Vec<Node<'d>>, Stop> {
        let mut nodes = Vec::new();
        let (this_live, other_live, this_to_other, other_to_this) =
            if self.req.this_is_newer { (news, olds, n2o, o2n) } else { (olds, news, o2n, n2o) };
        for t in this_live {
            let partner = this_to_other.get(*t).copied().flatten();
            let (o, n) = if self.req.this_is_newer { (partner, Some(*t)) } else { (Some(*t), partner) };
            nodes.push(node_of(o, n, cx)?);
        }
        for x in other_live {
            if other_to_this.get(*x).copied().flatten().is_none() {
                let (o, n) = if self.req.this_is_newer { (Some(*x), None) } else { (None, Some(*x)) };
                nodes.push(node_of(o, n, cx)?);
            }
        }
        Ok(nodes)
    }

    /// Two masters that stand for one: told as one change when anything in them differs (their shapes are compared as a page's are, and only whether they differ is kept).
    pub(super) fn master_pair(&self, so: &'d Arc<Master>, sn: &'d Arc<Master>) -> Result<(), Stop> {
        let before = self.dry.replace(Some(0));
        let result = (|| -> Result<(), Stop> {
            let pairs = self.master_pairs(&so.shapes, &sn.shapes)?;
            let ctx = SheetCtx { mode: Mode::Master, unit: Unit::Inch, layers: None, pairs: Some(&pairs) };
            let sheets = (SheetRef::Master(so.id), SheetRef::Master(sn.id));
            if !self.sheet_changes(&ctx, &sheets, &so.sheet, &sn.sheet)?.is_empty() {
                self.dry.set(Some(self.dry.get().unwrap_or(0).saturating_add(1)));
            }
            let mut cx = page_cx(None, None, Unit::Inch, (Owner::Master(so.id), Owner::Master(sn.id)), (u32::MAX, u32::MAX));
            cx.pairs = Some(pairs);
            self.shape_lists(&mut cx, &so.shapes, &sn.shapes, so.connects.iter().collect(), sn.connects.iter().collect())
        })();
        let found = self.dry.replace(before).unwrap_or(0);
        result?;
        if found > 0 {
            self.drawing_item(Kind::Masters, &format!("Master {}", master_name(sn)), Some("Master".to_owned()), None, Some("changed".to_owned()));
        }
        Ok(())
    }

    /// The shapes of two masters paired: by the one amount every number of the newer one is raised by, else by their order in the tree when both trees have the same form.
    pub(super) fn master_pairs(&self, old: &ShapeList, new: &ShapeList) -> Result<ShapePairs, Stop> {
        let mut old_shapes = Vec::new();
        let mut new_shapes = Vec::new();
        self.live_tree(old, 0, &mut old_shapes)?;
        self.live_tree(new, 0, &mut new_shapes)?;
        let mut pairs = ShapePairs::new();
        if old_shapes.len() != new_shapes.len() || old_shapes.is_empty() {
            return Ok(pairs);
        }
        let mut old_ids: Vec<u32> = old_shapes.iter().map(|(id, _)| *id).collect();
        let mut new_ids: Vec<u32> = new_shapes.iter().map(|(id, _)| *id).collect();
        old_ids.sort_unstable();
        new_ids.sort_unstable();
        let offset = old_ids.first().zip(new_ids.first()).and_then(|(o, n)| i64::from(*n).checked_sub(i64::from(*o)));
        if let Some(offset) = offset
            && old_ids.iter().zip(&new_ids).all(|(o, n)| i64::from(*o).checked_add(offset).is_some_and(|v| v == i64::from(*n)))
        {
            for (id, _) in &old_shapes {
                if let Some(new) = i64::from(*id).checked_add(offset).and_then(|v| u32::try_from(v).ok()) {
                    pairs.entry(*id).or_default().push(new);
                }
            }
            return Ok(pairs);
        }
        if old_shapes.iter().zip(&new_shapes).all(|((_, a), (_, b))| a == b) {
            for ((old_id, _), (new_id, _)) in old_shapes.iter().zip(&new_shapes) {
                pairs.entry(*old_id).or_default().push(*new_id);
            }
        }
        Ok(pairs)
    }

    /// The shapes of a tree and their depths, in document order, skipping deleted-member markers; one step for each shape.
    fn live_tree(&self, list: &ShapeList, depth: usize, into: &mut Vec<(u32, usize)>) -> Result<(), Stop> {
        if depth >= MAX_SHAPE_DEPTH {
            return Ok(());
        }
        for shape in list.iter() {
            if shape.del {
                continue;
            }
            self.step(1)?;
            into.push((shape.id, depth));
            if !shape.children.is_empty() {
                self.live_tree(&shape.children, depth.saturating_add(1), into)?;
            }
        }
        Ok(())
    }
}

/// Gives one shape of each list the other as its partner.
fn link(o: usize, n: usize, o2n: &mut [Option<usize>], n2o: &mut [Option<usize>]) {
    if let Some(slot) = o2n.get_mut(o) {
        *slot = Some(n);
    }
    if let Some(slot) = n2o.get_mut(n) {
        *slot = Some(o);
    }
}

/// By `ID`: the n-th shape of one `ID` against the n-th of the other; two shapes that carry different `UniqueID`s are two shapes that were given one number.
pub(super) fn pair_by_id(old: &ShapeList, new: &ShapeList, olds: &[usize], news: &[usize], o2n: &mut [Option<usize>], n2o: &mut [Option<usize>]) {
    let mut by_id: HashMap<u32, VecDeque<usize>> = HashMap::new();
    for n in news {
        if n2o.get(*n).copied().flatten().is_some() {
            continue;
        }
        if let Some(shape) = new.get(*n) {
            by_id.entry(shape.id).or_default().push_back(*n);
        }
    }
    for o in olds {
        if o2n.get(*o).copied().flatten().is_some() {
            continue;
        }
        let Some(shape) = old.get(*o) else { continue };
        let Some(queue) = by_id.get_mut(&shape.id) else { continue };
        let Some(front) = queue.front().copied() else { continue };
        let conflict = match (unique_of(shape), new.get(front).and_then(|s| unique_of(s))) {
            (Some(a), Some(b)) => a != b,
            _ => false,
        };
        if !conflict {
            queue.pop_front();
            link(*o, front, o2n, n2o);
        }
    }
}

/// By the pairs of two masters' shapes: an old shape against the new shape its `ID` stands for.
pub(super) fn pair_by_map(
    old: &ShapeList,
    new: &ShapeList,
    olds: &[usize],
    news: &[usize],
    pairs: &ShapePairs,
    o2n: &mut [Option<usize>],
    n2o: &mut [Option<usize>],
) {
    let mut by_id: HashMap<u32, VecDeque<usize>> = HashMap::new();
    for n in news {
        if let Some(shape) = new.get(*n) {
            by_id.entry(shape.id).or_default().push_back(*n);
        }
    }
    for o in olds {
        let Some(shape) = old.get(*o) else { continue };
        let Some(targets) = pairs.get(&shape.id) else { continue };
        for target in targets {
            let Some(n) = by_id.get_mut(target).and_then(VecDeque::pop_front) else { continue };
            if n2o.get(n).copied().flatten().is_none() {
                link(*o, n, o2n, n2o);
                break;
            }
        }
    }
}

/// By `UniqueID`.
pub(super) fn pair_by_unique<'d>(
    old: &'d ShapeList,
    new: &'d ShapeList,
    olds: &[usize],
    news: &[usize],
    o2n: &mut [Option<usize>],
    n2o: &mut [Option<usize>],
) {
    let mut by_unique: HashMap<&'d str, VecDeque<usize>> = HashMap::new();
    let left_new: Vec<usize> = news.iter().copied().filter(|n| n2o.get(*n).copied().flatten().is_none()).collect();
    for n in left_new {
        if let Some(unique) = new.get(n).and_then(|s| unique_of(s)) {
            by_unique.entry(unique).or_default().push_back(n);
        }
    }
    let left_old: Vec<usize> = olds.iter().copied().filter(|o| o2n.get(*o).copied().flatten().is_none()).collect();
    for o in left_old {
        if let Some(n) = old.get(o).and_then(|s| unique_of(s)).and_then(|u| by_unique.get_mut(u)).and_then(VecDeque::pop_front) {
            link(o, n, o2n, n2o);
        }
    }
}

/// The order of the paired: the shapes that are not in the longest run that keeps the order were put elsewhere in the stack.
pub(super) fn moved_pairs(olds: &[usize], o2n: &[Option<usize>]) -> HashMap<usize, (usize, usize)> {
    let paired: Vec<(usize, usize)> = olds.iter().filter_map(|o| o2n.get(*o).copied().flatten().map(|n| (*o, n))).collect();
    let mut by_new: Vec<usize> = paired.iter().map(|(_, n)| *n).collect();
    by_new.sort_unstable();
    let ranks: Vec<usize> = paired.iter().map(|(_, n)| by_new.partition_point(|x| x < n)).collect();
    let keep = longest_increasing(&ranks);
    let mut moved: HashMap<usize, (usize, usize)> = HashMap::new();
    for (rank_old, (((o, _), kept), rank_new)) in paired.iter().zip(keep).zip(ranks.iter()).enumerate() {
        if !kept {
            moved.insert(*o, (rank_old, *rank_new));
        }
    }
    moved
}
