//! Pass 1 of reading a page: the shape walk, the group bindings, the taken ids and the numbering.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::xml::El;

use super::{
    Cx, Kindof, Met, Numbered, Placed, connector_seen, face_of_element, glue_flipped, links, lists_own_glue, placed_by_data, shape_kind, style_dia,
};
use crate::error::{LimitKind, OdgError};
use crate::ext::docfile::{Binding, PageGroups};
use crate::members::given::GivenName;
use crate::read::Reader;
use crate::read::values::names::{Names, Ns};
use crate::write::elements::groups::GroupGlue;

/// What the walk of a page's shape elements finds.
pub(super) struct Walked<'t> {
    pub(super) order: Vec<Met<'t>>,
    pub(super) group_names: HashMap<&'t str, u32>,
    pub(super) by_name: HashMap<&'t str, usize>,
    pub(super) flipped: HashSet<usize>,
    pub(super) own: HashSet<usize>,
    pub(super) seen: Vec<super::super::onto::Seen<'t>>,
    pub(super) placed: HashMap<usize, Placed>,
    pub(super) terms: usize,
    /// The hyperlinks met, in document order.
    pub(super) links: Vec<LinkMet>,
    faced: HashSet<usize>,
}

/// What the entries of a page's groups say of them, by the address of the group's element.
pub(super) struct GroupsBound {
    /// What the connectors name the points of the groups by, for those whose entry says it.
    pub(super) glue: HashMap<usize, GroupGlue>,
    /// The groups whose entry says they were given another name than the element's.
    pub(super) given: HashMap<usize, GivenName>,
}

/// A hyperlink met: its address, the hyperlink it stands in by its place among those met, and whether a shape stands in it.
pub(super) struct LinkMet {
    pub(super) key: usize,
    pub(super) holds: bool,
    outer: Option<usize>,
}

/// Where an element of the walk stands: the group it is a member of (its place in the order), and the innermost hyperlink round it, inside that group.
#[derive(Clone, Copy, Default)]
struct Stands {
    group: Option<usize>,
    link: Option<usize>,
}

/// One step of the walk's stack: an element and where it stands, or the namespace mark to leave.
enum Step<'e> {
    Enter(&'e El, Stands),
    Leave(usize),
}

/// The children of `el` as steps, in document order.
fn children<'t>(el: &'t El, stands: Stands) -> Vec<Step<'t>> {
    let mut kids: Vec<Step<'t>> = el.elements().map(|k| Step::Enter(k, stands)).collect();
    kids.reverse();
    kids
}

/// Every drawing shape element of the page, in pre-order, with the `ID` it asks for, its kind and, for a group, its name and number.
pub(super) fn walk_page<'t>(r: &mut Reader, cx: &Cx<'_>, names: &mut Names<'t>, page: &'t El) -> Result<Walked<'t>, OdgError> {
    // The walk keeps its own stack of (element, declarations to undo): no input makes it recurse.
    let mut state = Walked {
        order: Vec::new(),
        group_names: HashMap::new(),
        by_name: HashMap::new(),
        flipped: HashSet::new(),
        own: HashSet::new(),
        seen: Vec::new(),
        placed: HashMap::new(),
        terms: 0,
        links: Vec::new(),
        faced: HashSet::new(),
    };
    let mut stack: Vec<Step<'t>> = children(page, Stands::default());
    while let Some(step) = stack.pop() {
        match step {
            Step::Leave(n) => names.leave(n),
            Step::Enter(el, stands) => enter_element(r, cx, names, el, stands, &mut state, &mut stack)?,
        }
    }
    Ok(state)
}

/// One element: a shape's entry in the walk's order, or a hyperlink, which has none and whose shapes are shapes of the list it stands in.
fn enter_element<'t>(
    r: &mut Reader,
    cx: &Cx<'_>,
    names: &mut Names<'t>,
    el: &'t El,
    stands: Stands,
    state: &mut Walked<'t>,
    stack: &mut Vec<Step<'t>>,
) -> Result<(), OdgError> {
    r.saw_element();
    let mark = names.enter(el);
    let key = el as *const El as usize;
    if links::is_link(names, el) {
        let link = Some(state.links.len());
        state.links.push(LinkMet { key, holds: false, outer: stands.link });
        stack.push(Step::Leave(mark));
        stack.extend(children(el, Stands { link, ..stands }));
        return Ok(());
    }
    let Some(kind) = shape_kind(names, el) else {
        names.leave(mark);
        return Ok(());
    };
    // Each hyperlink round the shape holds one: the walk outwards ends at the first that was told so.
    let mut link = stands.link;
    while let Some(met) = link.and_then(|at| state.links.get_mut(at)).filter(|met| !met.holds) {
        met.holds = true;
        link = met.outer;
    }
    let most = r.limits.max_shapes_per_page.min(diacraft_doc::MAX_SHAPES_PER_PAGE);
    if state.order.len() >= most {
        return Err(OdgError::Limit { kind: LimitKind::ShapesInAPage, max: most as u64 });
    }
    let attrs = names.attrs(el);
    if kind == Kindof::Connector {
        state.seen.push(connector_seen(names, el, key, &attrs));
    }
    if let Some(id) = attrs.peek(Ns::Xml, "id").or_else(|| attrs.peek(Ns::Draw, "id")) {
        state.by_name.entry(id).or_insert(key);
        // Only a shape a connector can name is asked how its glue points are numbered.
        if glue_flipped(r, cx, names, el, kind, &attrs, &mut state.terms) {
            state.flipped.insert(key);
        }
        if let Some(found) = placed_by_data(r, cx, names, el, kind, &attrs, &mut state.terms)? {
            state.placed.insert(key, found);
        }
    }
    // A group's own style carries none of DiaCraft's data: its `ID` is what the document file says of it, when it says anything, and that is told once
    // the walk has counted the groups of each name.
    let (id, group, marked, of_a_master) = if kind == Kindof::Group {
        let name = attrs.peek(Ns::Draw, "name").unwrap_or_default();
        let count = state.group_names.entry(name).or_insert(0);
        *count = count.saturating_add(1);
        (None, Some((name, *count)), None, false)
    } else {
        let (id, glue_own, marked, of_a_master) = style_dia(r, cx, &attrs);
        if glue_own && lists_own_glue(kind) {
            state.own.insert(key);
        }
        (id, None, marked, of_a_master)
    };
    // A group's face: the first marked custom shape of the group, which DiaCraft writes in no hyperlink.
    let face = face_of_element(r, marked.filter(|_| stands.link.is_none()), (kind, stands.group), &mut state.faced);
    let name = attrs.peek(Ns::Draw, "name");
    let at = state.order.len();
    state.order.push(Met {
        key,
        id: id.filter(|_| face.is_none()),
        kind,
        modelled: face.is_none(),
        stands: kind != Kindof::Group,
        group,
        bound: Binding::No,
        parent: stands.group,
        name,
        face,
        of_a_master,
        left_to_master: false,
    });
    stack.push(Step::Leave(mark));
    if kind == Kindof::Group {
        stack.extend(children(el, Stands { group: Some(at), link: None }));
    }
    Ok(())
}

/// A group finds its entry once every group is counted: by its number among those of its name, or by its name alone when no other group of the page
/// has it (an entry with no `nth`, which binds to no group once others share its name). → what the entries say of the groups.
pub(super) fn bind_groups(group_names: &HashMap<&str, u32>, groups: &PageGroups, order: &mut [Met<'_>]) -> GroupsBound {
    let mut bound = GroupsBound { glue: HashMap::new(), given: HashMap::new() };
    for met in order {
        let Some((name, nth)) = met.group else { continue };
        let unique = group_names.get(name).is_some_and(|n| *n == 1);
        met.bound = Binding::of(groups, name, nth, unique);
        let entry = met.bound.get(groups, name);
        met.id = entry.and_then(|e| e.id);
        if let Some(found) = entry.and_then(|e| e.glue) {
            bound.glue.insert(met.key, found);
        }
        if let Some(found) = entry.and_then(|e| e.given.as_ref()).filter(|given| given.as_ref() != name) {
            bound.given.insert(met.key, GivenName { drawn: Arc::from(name), given: Arc::clone(found) });
        }
    }
    bound
}

/// The ids the shapes and the document file's entries take, and each id's first shape.
pub(super) fn taken_ids(
    r: &mut Reader,
    order: &[Met<'_>],
    groups: &mut PageGroups,
    group_names: &HashMap<&str, u32>,
) -> (HashSet<u32>, HashMap<u32, usize>) {
    let mut taken: HashSet<u32> = HashSet::new();
    let mut owner: HashMap<u32, usize> = HashMap::new();
    for (at, met) in order.iter().enumerate() {
        if let Some(id) = met.id
            && taken.insert(id)
        {
            owner.insert(id, at);
        }
    }
    // An entry no group takes keeps its `ID` all the same: no other shape is numbered it, so a formula that names it reads no shape and never another one.
    taken.extend(groups.values().filter_map(|e| e.id));
    // An entry with no `nth` that a name several groups have is read for none of them: it is dropped here, and the page says so.
    let held = groups.len();
    groups.retain(|(name, nth), _| nth.is_some() || group_names.get(name.as_str()).is_none_or(|n| *n < 2));
    if groups.len() < held {
        r.warn_once("diacraft_group_name_shared", || {
            "DiaCraft's document file holds data for a group whose name several groups of a page have now (it was copied or renamed in another program): that data is not read".to_owned()
        });
    }
    (taken, owner)
}

/// Each shape's ordinal, `ID`, copy flag, whether the page models it, its group binding and its face.
pub(super) fn assign_ids(r: &mut Reader, order: &[Met<'_>], owner: &HashMap<u32, usize>, taken: &HashSet<u32>) -> HashMap<usize, Numbered> {
    let mut out = HashMap::with_capacity(order.len());
    let mut next = 1u32;
    // The numbers of the shapes that stand for members left to a master, which are none of the drawing's: from the last there is, so that they take none that a shape of it has or is given.
    let mut last = u32::MAX;
    for (at, met) in order.iter().enumerate() {
        let ordinal = u32::try_from(at + 1).unwrap_or(u32::MAX);
        let own = met.id.filter(|id| owner.get(id) == Some(&at));
        // A shape whose DiaCraft id an earlier shape holds is a copy: it is read from its native markup alone.
        let copy = met.id.is_some() && own.is_none();
        let id = match own {
            Some(id) => id,
            // A group's own figure, and a group with nothing in it that no entry places, are no shapes of the model, and take no number.
            None if !met.modelled => 0,
            None if met.left_to_master => {
                while taken.contains(&last) {
                    last = last.saturating_sub(1);
                }
                let id = last;
                last = last.saturating_sub(1);
                id
            }
            None => {
                if met.id.is_some() {
                    r.warn("diacraft_id_repeated", || "a shape's DiaCraft id is held by an earlier shape too; it is read as a copy".to_owned());
                }
                while taken.contains(&next) {
                    next = next.saturating_add(1);
                }
                let id = next;
                next = next.saturating_add(1);
                id
            }
        };
        out.insert(
            met.key,
            Numbered { ordinal, id, copy, modelled: met.modelled, bound: met.bound, face: met.face, left_to_master: met.left_to_master },
        );
    }
    out
}

/// The stamps that more than one group with no name of the page has: each group's members are the modelled shapes the walk met inside it, in document order,
/// and its stamp the names they have ([`crate::ext::items::group_fp`], as a group is stamped when its item is written). Each member is charged.
pub(super) fn ambiguous_stamps(r: &mut Reader, order: &[Met<'_>]) -> Result<HashSet<crate::ext::fingerprint::Fp>, OdgError> {
    let unnamed = |m: &Met<'_>| m.kind == Kindof::Group && m.modelled && m.group.is_some_and(|(name, _)| name.is_empty());
    let mut members: HashMap<usize, Vec<Option<&str>>> = HashMap::new();
    for met in order.iter().filter(|m| m.modelled) {
        if let Some(group) = met.parent.filter(|g| order.get(*g).is_some_and(unnamed)) {
            members.entry(group).or_default().push(met.name);
        }
    }
    r.take_items(members.values().map(Vec::len).sum())?;
    let mut seen: HashMap<crate::ext::fingerprint::Fp, u32> = HashMap::new();
    for (at, met) in order.iter().enumerate() {
        if !unnamed(met) {
            continue;
        }
        let names = members.get(&at).map_or(&[][..], Vec::as_slice);
        let count = seen.entry(crate::ext::items::group_fp(names.iter().copied())).or_insert(0);
        *count = count.saturating_add(1);
    }
    Ok(seen.into_iter().filter(|(_, n)| *n > 1).map(|(fp, _)| fp).collect())
}
