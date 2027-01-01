//! The phases of comparing one page of the model with its page of the file.

mod layers_unsaid;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::cells_of;

use super::args::ComparePage;
use super::connects_from::ConnectsFrom;
use super::face_edit::face_edit;
use super::file_shapes::FileShapes;
use super::page_shadows::PageShadows;
use super::turned_glue::{stands_upright, turned_glue};
use super::{
    Changes, FrameChange, GlueTo, Home, Joined, Node, Nodes, PageDiff, Pair, ShapeDiff, classify, classify_shape, deleted, glue, glued_to_groups,
    hidden_texts, levels, news_of, pose_cells_same, same_page_pose, unkept_in_file,
};
use crate::ext::member_positions::any_formula;
use crate::ext::native::frame_of_master::is_moved;
use crate::index::PageShapes;
use crate::write::elements::groups::FRAME_TOLERANCE;
use crate::write::elements::own::{self, PageTurn};
use crate::write::{WriteError, WriteWork, elements, splice, styling};
use layers_unsaid::UnsaidLayers;

/// How far a length of a member's page pose may be off the file's, in inches, when a group around it was fitted again and nothing went into or out of a group: more than what the nine places its
/// cells are kept to add up to, and far less than a person types on purpose.
const FITTED_AGAIN: f64 = 5e-8;

/// The mutable state of the per-shape pass over a page.
pub(super) struct PageLoop<'d> {
    glue_of: HashMap<u32, [Option<Option<GlueTo>>; 2]>,
    copies: HashSet<u32>,
    one_d_targets: HashSet<u32>,
    changed_own: Vec<bool>,
    changed_above: Vec<bool>,
    glued_rows: Option<HashMap<u32, Vec<u32>>>,
    layers_made: bool,
    places: styling::shadow::Places,
    resolver: diacraft_doc::Resolver<'d>,
    connects_from: ConnectsFrom<'d>,
    files: FileShapes<'d>,
    moved: Vec<bool>,
    regrouped: bool,
}

/// What the comparison of one shape adds to for its page: the glued rows, whether the layers are made, and the ends that lost their glue.
type PageGlue<'a> = (&'a mut Option<HashMap<u32, Vec<u32>>>, &'a mut bool, &'a HashMap<u32, [bool; 2]>);

/// What the page lost and gained besides its shapes' own cells.
pub(super) fn lost_and_gained(
    ctx: &ComparePage<'_, '_>,
    page: &mut PageDiff,
    (nodes, replaced): (&Nodes<'_>, &HashSet<u32>),
) -> Result<(), WriteError> {
    // What the page lost and gained besides its shapes' own cells, before the shapes are compared: the shapes the model deleted, the levels it reordered, the new
    // shapes, and the glue that went (a connector's end formulas change with it).
    page.deleted = deleted(nodes);
    page.levels = levels(nodes);
    page.new = news_of(ctx.doc, ctx.indexes.0, replaced)?;
    Ok(())
}

/// The layers a new shape is written on, when the page gains a shape. A shape of the file that is written as another element (`super::replaced`) keeps the layer its element named, also one that no row
/// of the page stands for.
pub(super) fn layers_for_new_shapes(
    ctx: &ComparePage<'_, '_>,
    page: &mut PageDiff,
    nodes: &Nodes<'_>,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    // The layers a new shape is written on are looked at only for a page that gains a shape.
    if page.new.is_empty() {
        return Ok(());
    }
    page.layers = elements::layers::PageLayers::of(ctx.markup.as_deref(), &ctx.doc.sheet, ctx.added, work)?;
    let mut files = FileShapes::of_page(ctx.file);
    for new in &page.new {
        let Some(ord) = ctx.indexes.0.ordinal(new.shape.id) else { continue };
        let Some(was) = nodes.by_ord.get(&ord).and_then(|at| nodes.base.get(*at)) else { continue };
        let read = files.at(ord, ctx.in_file.page(), work)?.unwrap_or(was.shape);
        page.layers.keep_of(new.shape.id, read, work)?;
    }
    Ok(())
}

/// The moved members and groups of the page, and the shapes of the file that something names.
pub(super) fn named_ids(
    ctx: &ComparePage<'_, '_>,
    page: &mut PageDiff,
    (nodes, replaced): (&Nodes<'_>, &HashSet<u32>),
    work: &mut WriteWork,
) -> Result<(Vec<bool>, bool), WriteError> {
    glue::made_connectors::glue_what_is_on_them(page, ctx.doc, (nodes, ctx.indexes.0, &ctx.in_file), work)?;
    glue::by_formula::find(page, ctx, nodes, work)?;
    // **The shapes of the file that something names get their `ID`s**: those a formula of a new shape or a new connection names, and those the writing before
    // this one found the file numbers otherwise than the model does. A save that puts, takes away or moves a shape moves places, and the reader numbers by place.
    // The lists of the nodes the model holds as the file has them: a node whose list is another is one that Group, Ungroup, Add to Group or Remove from Group moved.
    let mut moved = vec![false; nodes.doc.len()];
    for (i, d) in nodes.doc.iter().enumerate() {
        let b = nodes.by_ord.get(&d.ord).and_then(|b| nodes.base.get(*b));
        moved[i] = b.is_none_or(|b| b.home != d.home) || d.parent.is_some_and(|p| moved.get(p).copied().unwrap_or(false));
    }
    let regrouped = nodes.doc.iter().any(|d| nodes.by_ord.get(&d.ord).and_then(|b| nodes.base.get(*b)).is_some_and(|b| b.home != d.home))
        || page.new.iter().any(|n| n.in_group.is_some());
    let moves = !page.new.is_empty() || !page.deleted.is_empty() || !page.levels.is_empty() || regrouped;
    if moves {
        work.moved_pages.insert(ctx.at);
    }
    if regrouped {
        page.regroup = Some(splice::shapes::regroup::Tree::of(ctx.doc, ctx.indexes.0, replaced, &page.new, work)?);
    }
    page.stamped = splice::shapes::named::wanted_of_new(page, work, ctx.limits)?;
    // Those that the glue of a new end names in DiaCraft's data, which has the number alone.
    page.stamped.extend(named_by_carried_glue(page, &nodes.doc, work)?);
    // And those a connection names that DiaCraft's data keeps: a new one, for the ones the file holds had it. (A flat drawing keeps none.)
    if !work.flat {
        let held: HashSet<u32> = work.base_kept_glue.iter().flat_map(|glue| glue.named(ctx.doc.id)).collect();
        page.stamped.extend(work.kept_glue.named(ctx.doc.id).filter(|id| !held.contains(id)));
    }
    page.stamped.extend(work.stamps.range((ctx.at, 0)..=(ctx.at, u32::MAX)).map(|(_, id)| *id));
    page.stamped.extend(named_from_outside(ctx, &nodes.doc, moves, work)?);
    Ok((moved, regrouped))
}

/// The shapes of the file (`doc`) that a comment, a link of a data set or an issue of Check Diagram names and that the file would number otherwise than the model does.
/// On a page that `moves` places, such a shape keeps its number only when the file holds its own `ID`; a data link or an issue, which names the model's
/// number as it is, is asked on any page. **A group's `ID` rides in DiaCraft's document file**, which a flat drawing has none of: a comment asks for no group of a flat drawing, and a data link or an
/// issue asks for one only when its number is another in the file, for then the save is refused.
fn named_from_outside(ctx: &ComparePage<'_, '_>, doc: &[Node<'_>], moves: bool, work: &mut WriteWork) -> Result<Vec<u32>, WriteError> {
    let outside = Arc::clone(&work.named_outside);
    // (A comment's tie goes by the number the file gives its shape, so only a page that moves places needs its `ID`.)
    let comments = if moves { outside.comments(ctx.doc.id) } else { &[] };
    let data = outside.data(ctx.doc.id);
    if comments.is_empty() && data.is_empty() {
        return Ok(Vec::new());
    }
    let fresh = ctx.in_file.page();
    work.charge_steps(comments.len().saturating_add(data.len()).saturating_add(doc.len()).saturating_add(fresh.ordinal_map().len()))?;
    let named: HashSet<u32> = comments.iter().chain(data).copied().collect();
    let read_as: HashMap<u32, u32> = fresh.ordinal_map().iter().map(|(id, ord)| (*ord, *id)).collect();
    let by_data: HashSet<u32> = if work.flat { data.iter().copied().collect() } else { HashSet::new() };
    let asked = doc.iter().filter(|n| named.contains(&n.id) && (!work.flat || !own::is_drawn_group(n.shape) || by_data.contains(&n.id)));
    let renumbered = |n: &&Node<'_>| {
        let group = own::is_drawn_group(n.shape);
        let holds = if group { work.flat } else { fresh.has_tier2(n.id) };
        read_as.get(&n.ord) != Some(&n.id) || (moves && !holds)
    };
    Ok(asked.filter(renumbered).map(|n| n.id).collect())
}

/// The shapes of the file only, among those something names.
pub(super) fn file_shapes_only(held: &PageShapes, page: &mut PageDiff, new_ids: &HashSet<u32>) {
    // The shapes of the file only: a new shape is given its number when it is written, and a shape the model deleted is no shape.
    let deleted = &page.deleted;
    page.stamped.retain(|id| !new_ids.contains(id) && held.ordinal(*id).is_some() && !deleted.contains(&held.ordinal(*id).unwrap_or(0)));
}

/// The poses of the shapes connectors are glued to anew.
pub(super) fn glued_target_poses(page: &mut PageDiff, nodes: &Nodes<'_>, work: &mut WriteWork) {
    // The poses of the shapes connectors are glued to anew: one look at each shape of the page, when any is.
    if !page.new_connects.is_empty() || page.glue.iter().any(|g| g.to.is_some()) {
        let glued_to = page.glue.iter().filter_map(|g| g.to.map(|to| to.target));
        let targets: HashSet<u32> = page.new_connects.iter().map(|c| c.to_sheet).chain(glued_to).collect();
        // The flips as the page shows them (R38 under R60: a target's glue ids are numbered by its page flips), and the turn of one whose element does not say it.
        let pose = |shape: &diacraft_doc::Shape, outer: PageTurn| {
            let angle = if stands_upright(shape) { outer.then(&shape.sheet)?.angle } else { 0.0 };
            Some(PageTurn { angle, flips: own::page_flips(&shape.sheet, outer)? })
        };
        work.order_steps = work.order_steps.saturating_add((nodes.doc.len() + page.new.len()) as u64);
        let of_file = nodes.doc.iter().map(|n| (n.id, n.shape, n.outer_turn));
        let of_new = page.new.iter().map(|n| (n.shape.id, &*n.shape, n.outer_turn));
        page.target_poses = of_file
            .chain(of_new)
            .filter(|(id, _, _)| targets.contains(id))
            .filter_map(|(id, shape, outer)| pose(shape, outer).filter(|pose| !pose.is_upright()).map(|pose| (id, pose)))
            .collect();
    }
}

/// What the model did to each end of the connectors whose glue it changed, by the connector's ordinal.
pub(super) fn connector_ends(page: &PageDiff) -> HashMap<u32, [Option<Option<GlueTo>>; 2]> {
    // What the model did to each end of the connectors whose glue it changed, by the connector's ordinal.
    let mut glue_of: HashMap<u32, [Option<Option<GlueTo>>; 2]> = HashMap::new();
    for edit in &page.glue {
        glue_of.entry(edit.ord).or_default()[usize::from(!edit.start)] = Some(edit.to);
    }
    glue_of
}

/// The shapes read as copies, by `ID`, indexed once.
fn copy_index(in_file: &PageShapes, work: &mut WriteWork) -> HashSet<u32> {
    // The shapes read as copies, by `ID`, indexed once (each is one look, charged as the page's other lookups are).
    work.order_steps = work.order_steps.saturating_add(in_file.copies().len() as u64);
    in_file.copies().iter().copied().collect()
}

/// The `ID`s of the lines and connectors of the file (`doc`) that a new connection of the page or an end glued anew is glued to: no element says such glue, and DiaCraft's data says it by the number of the
/// shape. One look at each shape.
fn named_by_carried_glue(page: &PageDiff, doc: &[Node<'_>], work: &mut WriteWork) -> Result<Vec<u32>, WriteError> {
    let anew = page.glue.iter().filter_map(|g| g.to).map(|to| to.target);
    let targets: HashSet<u32> = page.new_connects.iter().map(|c| c.to_sheet).chain(anew).collect();
    if targets.is_empty() {
        return Ok(Vec::new());
    }
    work.charge_steps(page.new_connects.len().saturating_add(page.glue.len()).saturating_add(doc.len()))?;
    Ok(doc.iter().filter(|n| targets.contains(&n.id) && own::is_segment(n.shape)).map(|n| n.id).collect())
}

/// The `ID`s of the shapes with two ends that the model glues a connector of the file to anew, those of the file (`doc`) and those the model made: one look at each shape.
fn one_d_targets(page: &PageDiff, doc: &[Node<'_>], work: &mut WriteWork) -> Result<HashSet<u32>, WriteError> {
    let targets: HashSet<u32> = page.glue.iter().filter_map(|g| g.to).map(|to| to.target).collect();
    if targets.is_empty() {
        return Ok(HashSet::new());
    }
    work.charge_steps(page.glue.len().saturating_add(page.new.len()).saturating_add(doc.len()))?;
    let made = page.new.iter().map(|n| (n.shape.id, &*n.shape));
    let shapes = doc.iter().map(|n| (n.id, n.shape)).chain(made);
    Ok(shapes.filter(|(id, shape)| targets.contains(id) && own::is_segment(shape)).map(|(id, _)| id).collect())
}

/// The state of the per-shape loop, with its shared lookups made.
pub(super) fn prepare_loop<'d>(
    ctx: &ComparePage<'_, 'd>,
    page: &PageDiff,
    nodes: &Nodes<'_>,
    moved: Vec<bool>,
    regrouped: bool,
    glue_of: HashMap<u32, [Option<Option<GlueTo>>; 2]>,
    work: &mut WriteWork,
) -> Result<PageLoop<'d>, WriteError> {
    let one_d_targets = one_d_targets(page, &nodes.doc, work)?;
    let copies = copy_index(ctx.in_file.page(), work);
    let n = nodes.doc.len();
    let state = PageLoop {
        glue_of,
        copies,
        one_d_targets,
        changed_own: vec![false; n],
        changed_above: vec![false; n],
        // The rows each shape has connectors glued to, by `ID`: made from the page's connections the first time a turned shape asks.
        glued_rows: None,
        // The page's layers, made for a page that gains a shape, and else when a shape of the file is put on a layer the save declares.
        layers_made: !page.new.is_empty(),
        // Where the shapes of the page are, found when a changed shadow first asks.
        places: styling::shadow::Places::default(),
        resolver: diacraft_doc::Resolver::new(ctx.fills.document),
        connects_from: ConnectsFrom::default(),
        // The shapes the page of the file reads as, found when a changed shape of a page that a save of the session wrote first asks.
        files: FileShapes::of_page(ctx.file),
        moved,
        regrouped,
    };
    Ok(state)
}

/// The ends that lost their glue, by the ordinal of their connector: found once for the page, however many of its shapes change.
fn unglued_ends(page: &PageDiff) -> HashMap<u32, [bool; 2]> {
    let mut unglued: HashMap<u32, [bool; 2]> = HashMap::new();
    for lost in page.glue.iter().filter(|end| end.to.is_none()) {
        unglued.entry(lost.ord).or_default()[usize::from(!lost.start)] = true;
    }
    unglued
}

/// Counts the group `d` that is given its `ID` by this save. A flat drawing has no document file for a group's ID: the group counts only when a pass before found that the file gives it another number
/// than the drawing does, and its ID stays its own otherwise.
fn stamp_group(ctx: &ComparePage<'_, '_>, page: &mut PageDiff, d: &Node<'_>, work: &mut WriteWork) {
    if own::is_drawn_group(d.shape) && page.stamped.contains(&d.id) && (!work.flat || work.stamps.contains(&(ctx.at, d.id))) {
        page.stamped_groups.push(d.id);
        work.stamped_groups.insert((ctx.doc.id, d.id));
    }
}

/// The per-shape loop of a page's comparison.
pub(super) fn compare_shapes<'d>(
    ctx: &ComparePage<'_, 'd>,
    page: &mut PageDiff,
    nodes: &Nodes<'_>,
    run: &mut PageLoop<'d>,
    work: &mut WriteWork,
) -> Result<bool, WriteError> {
    let PageLoop {
        glue_of,
        copies,
        one_d_targets,
        changed_own,
        changed_above,
        glued_rows,
        layers_made,
        places,
        resolver,
        connects_from,
        files,
        moved,
        regrouped,
    } = run;
    let file = ctx.shadows.file_with(ctx.base);
    let shadows = PageShadows::new(ctx, &file, work);
    let unglued = unglued_ends(page);
    let unsaid = UnsaidLayers::of(ctx, work)?;
    for (i, d) in nodes.doc.iter().enumerate() {
        page.survivors.push((d.id, d.ord));
        let Some(&bi) = nodes.by_ord.get(&d.ord) else { return Err(WriteError::Mismatch("a shape of the drawing is not in the file")) };
        let b = nodes.base.get(bi).ok_or(WriteError::Mismatch("a shape of the drawing is not in the file"))?;
        // A shape whose layer the name it keeps would no longer say once the rows are changed is compared as if the file read otherwise: the difference is carried.
        let patched = match &unsaid {
            Some(unsaid) => unsaid.base_for(d.ord, files.at(d.ord, ctx.in_file.page(), work)?.unwrap_or(b.shape), b.shape, d.shape),
            None => None,
        };
        let patched = patched.as_ref().map(|shape| Node { shape, ..*b });
        let b = patched.as_ref().unwrap_or(b);
        changed_own[i] = !pose_cells_same(&b.shape.sheet, &d.shape.sheet);
        changed_above[i] = d.parent.is_some_and(|p| changed_above.get(p).copied().unwrap_or(false) || changed_own.get(p).copied().unwrap_or(false));
        let dh = page.grew_by();
        let in_file = ctx.in_file.has_tier2(b.id);
        let copy = ctx.in_file.read_as(b.id).is_some_and(|id| copies.contains(&id));
        let glued_anew = glue_of
            .get(&d.ord)
            .is_some_and(|ends| ends.iter().flatten().flatten().any(|to| matches!(to.at, Joined::New(_)) || one_d_targets.contains(&to.target)));
        let glue_now =
            if own::is_segment(d.shape) && (in_file || glued_anew) { Some(connects_from.glue_of(ctx.doc, d.shape, &d.outer, work)?) } else { None };
        let glued = if classify_shape::end_cells_differ(b.shape, d.shape) { connects_from.ends_of(ctx.doc, d.id, work)? } else { [true; 2] };
        let pair = Pair {
            base: b,
            doc: d,
            file: files.of((b, d), ctx.in_file.page(), work)?.unwrap_or(b.shape),
            fills: ctx.fills,
            // The cells of a shape moved into or out of a group are another frame's, whatever they say: its page pose is worked out through each side's map of the groups around it.
            pose_may_differ: changed_own[i] || changed_above[i] || dh != 0.0 || moved[i],
            dh,
            in_file,
            copy,
            glue: glue_of.get(&d.ord).copied().unwrap_or_default(),
            glued,
            one_d_targets,
            glue_now,
            stale: ctx.in_file.stale(b.id),
            natives: ctx.in_file.natives(b.id),
            words: ctx.in_file.markup_words(b.id),
            restyled: ctx.shadows.words.restyled(b.shape.sheet.links, d.shape.sheet.links, work)?,
            held: ctx.indexes.0,
            stamp: !own::is_drawn_group(d.shape) && page.stamped.contains(&d.id),
            moved: moved[i],
            remeasured: (moved[i] || changed_above[i]).then(|| if moved[i] || *regrouped { FRAME_TOLERANCE } else { FITTED_AGAIN }),
            page: ctx.doc,
            places: &*places,
            resolver: &*resolver,
            shadows: &shadows,
        };
        stamp_group(ctx, page, d, work);
        if let Some(change) = classify(&pair, work).map_err(|e| e.on_shape(ctx.at, d.id, &d.shape.sheet))? {
            record_shape_change(ctx, page, (d, b), &pair, change, (glued_rows, layers_made, &unglued), work)?;
        }
        // The figure a group of the file draws itself.
        if own::is_drawn_group(d.shape) {
            let stands = dh == 0.0 && pair.remeasured.is_some_and(|by| same_page_pose(b, d, by));
            let figured = Pair { pose_may_differ: pair.pose_may_differ && !stands, ..pair };
            compare_face(ctx, page, &figured, work)?;
        }
    }
    Ok(*layers_made)
}

/// What the save does to the figure that the group of `figured` draws itself.
fn compare_face(ctx: &ComparePage<'_, '_>, page: &mut PageDiff, figured: &Pair<'_>, work: &mut WriteWork) -> Result<(), WriteError> {
    let (b, d) = (figured.base, figured.doc);
    let figure = work.figures.get(&(ctx.doc.id, d.id)).cloned();
    let given = ctx.shadows.words.master_gives_others((b.shape, d.shape, figure.as_deref()), &ctx.in_file, &mut work.cells_compared);
    let face = (ctx.indexes.1.face_of_group(d.ord), figure, given);
    let Some(mut edit) = face_edit(figured, face, work).map_err(|e| e.on_shape(ctx.at, d.id, &d.shape.sheet))? else { return Ok(()) };
    // Words that are hidden, or were in the file, go from the face to the group's entry or come from there: the paragraphs of the file's face are not theirs.
    let hides = hidden_texts::is_hidden(figured, work) || hidden_texts::was_hidden(figured, work);
    work.hidden_words_moved |= hides;
    if let (Some(element), Some(now), false) = (edit.file, &edit.now, hides) {
        let group = (b.shape, d.shape, now.figure.as_deref());
        edit.words = ctx.shadows.words.kept(element, group, (ctx.doc, ctx.base), &ctx.in_file, &mut work.cells_compared);
    }
    page.faces.push(edit);
    Ok(())
}

/// What a changed shape carries into the page's result.
fn record_shape_change(
    ctx: &ComparePage<'_, '_>,
    page: &mut PageDiff,
    (d, b): (&Node<'_>, &Node<'_>),
    pair: &Pair<'_>,
    mut change: ShapeDiff,
    (glued_rows, layers_made, unglued): PageGlue<'_>,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    // A turn or a flip that DiaCraft's data carries for a member of a turned or flipped group is written as the page shows it (the reader takes it
    // back into the group's frame with the markup's).
    // (A line or a connector is left as it is: the reader takes no turn of the group off its flips, which its markup does not say.)
    if let Some(edit) = change.tier2.as_mut().filter(|_| !change.one_d) {
        if d.outer_turn != own::PageTurn::NONE {
            edit.delta.in_a_turned_group = true;
            own::carry_long_turn(&mut edit.delta, &d.shape.sheet);
            edit.delta.read_as = cells_of(
                ["Angle", "FlipX", "FlipY"].into_iter().filter_map(|name| edit.delta.cells.get_key_value(name)).map(|(n, c)| (n.clone(), c.clone())),
            );
        }
        crate::ext::native::turn_cells_on_page(&mut edit.delta.cells, d.outer_turn);
    }
    // A member of a group of the file, and a shape of the file put into a new group (its group is no node, but its `home` is not the page's).
    // (So has one whose data says anew which cells of its frame are its master's.)
    let says_places = |edit: &own::Tier2Edit| {
        let of_the_frame = edit.of_master.is_some() && (d.of_changed_master || is_moved(&b.shape.sheet, &d.shape.sheet));
        any_formula(&edit.delta.cells) || of_the_frame && any_formula(&d.shape.sheet.cells)
    };
    if (d.parent.is_some() || d.home == Home::New) && change.tier2.as_ref().is_some_and(says_places) {
        work.member_positions = true;
    }
    // The ends of this shape that lost their glue: a segment the file holds as a polyline carries its glue in DiaCraft's data, which the edit of its tier 2 takes them out of.
    if let Some(edit) = change.tier2.as_mut()
        && let Some(&[begin, end]) = unglued.get(&d.ord)
    {
        edit.unglued = [edit.unglued[0] || begin, edit.unglued[1] || end];
    }
    if change.tier2.is_some() && ctx.in_file.has_top_words(b.id) {
        change.style = classify_shape::say_top(pair, change.style);
    }
    let given = ctx.in_file.default_margins(b.id);
    change.style = classify_shape::settle_margins(pair, (change.style.take(), change.text.as_ref()), given, work)?;
    if matches!(change.frame, FrameChange::Reshape { .. }) && !change.group {
        change.turned_glue = turned_glue(ctx.doc, pair, glued_rows, work);
    }
    // A shape of the file that the model put on a layer the save itself declares gets its `draw:layer` written, so that another
    // program shows it on that layer; every other shape of the file keeps the layer it named, but one whose layer was renamed or removed follows it (`PageLayers::writes`,
    // written at splice time). A group (`draw:g`) has no `draw:layer`.
    if !ctx.added.is_empty() && !change.group && !own::one_cell_same(&b.shape.sheet, &d.shape.sheet, "LayerMember") {
        if !*layers_made {
            page.layers = elements::layers::PageLayers::of(ctx.markup.as_deref(), &ctx.doc.sheet, ctx.added, work)?;
            *layers_made = true;
        }
        let layer = page.layers.of_shape(&d.shape.sheet);
        work.order_steps = work.order_steps.saturating_add(ctx.added.len() as u64);
        if ctx.added.iter().any(|l| l.name == layer.name) {
            change.layer = Some(layer.name);
        }
    }
    page.shapes.push(change);
    Ok(())
}

/// The page's layers when a figure is written.
pub(super) fn figures_on_layer(ctx: &ComparePage<'_, '_>, page: &mut PageDiff, layers_made: bool, work: &mut WriteWork) -> Result<(), WriteError> {
    // A figure written is on the group's layer, which the page's layers name.
    if !page.faces.is_empty() && !layers_made {
        page.layers = elements::layers::PageLayers::of(ctx.markup.as_deref(), &ctx.doc.sheet, ctx.added, work)?;
    }
    Ok(())
}

/// The groups of the file the edit changed something under, and what is glued to the groups a note is made of.
pub(super) fn unkept_groups(ctx: &ComparePage<'_, '_>, page: &mut PageDiff, nodes: &Nodes<'_>, run: &PageLoop<'_>, work: &mut WriteWork) {
    // The groups of the file the edit changed something under, whose frame is not the box of their members; and what is glued to the groups a note is made of.
    let figures = std::sync::Arc::clone(&work.figures);
    let changes = Changes { own: &run.changed_own, deleted: &page.deleted, new: &page.new, moved: run.regrouped };
    page.unkept = unkept_in_file(nodes, &changes, (page.page_at, ctx.in_file.page()), (&figures, ctx.doc.id), work);
    if !page.unkept.is_empty() || page.new.iter().any(|n| own::is_drawn_group(&n.shape)) {
        page.glued_to_groups = glued_to_groups(ctx.doc, nodes, &page.new);
        page.kept_frames = elements::groups::kept_frames(ctx.doc, &mut work.order_steps);
    }
}
