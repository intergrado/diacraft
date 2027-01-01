//! What a delete or a cut reads of the containers and the lists of a page (`draw::protect::deletable_with`, which holds the rule): one read of the page, its work charged.

mod flowchart;

pub(crate) use flowchart::{Flowchart, Swimlanes};

use std::cell::RefCell;
use std::collections::HashSet;

use diacraft_doc::{Document, Resolver, ShapeRef};

use super::membership::{Graph, flow_ties};
use super::page::Page;
use super::settings::Settings;
use super::{flowchart_of, is_flowchart_frame, is_flowchart_part, is_list_of_phases, is_pool_frame, lists, lock_holds};
use crate::draw::text::worded;
use crate::draw::{Problem, require_page};

/// What a delete or a cut reads of the containers and the lists of a page (`draw::protect::deletable_with`, which holds the rule): one read of the page, its work charged.
/// The graph keeps what the ends of the page's lines are glued to, read when first asked ([`Holders::shapes_joined`]).
pub(crate) struct Holders<'a>(Page<'a>, RefCell<Graph>);

/// What a container is to a flowchart, for a shape that it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Band {
    /// A lane, and the list that holds it when one does.
    Lane(Option<u32>),
    /// A phase, or a list of lanes or of phases.
    Beside,
    /// Another container that this list holds, which may be a lane of a file: [`Holders::swimlanes`] says whether it is.
    Listed(u32),
    /// None of these.
    No,
}

impl<'a> Holders<'a> {
    pub(crate) fn read(doc: &'a Document, page: u32) -> Result<Holders<'a>, Problem> {
        require_page(doc, page)?;
        Ok(Holders(Page::read(doc, page)?, RefCell::default()))
    }

    /// Charges `steps` to the budget of the read, which is the edit's: for a caller that goes through what it was told more than once.
    pub(crate) fn charge(&self, steps: usize) -> Result<(), Problem> {
        self.0.work.charge(steps)
    }

    /// What the shape `id` holds as a whole: a container's members, then a list's, each once, as a delete of it takes them. A list of lanes and a phase hold no shape that a lane holds. Empty for a shape
    /// that holds none and for an `ID` that is not a shape of the page's list.
    pub(crate) fn parts(&self, id: u32) -> Result<Vec<u32>, Problem> {
        self.0.parts_of(id)
    }

    /// Every shape that the container `id` names as its member (code 1): for a list of lanes and for a phase the shapes of the lanes too, which [`Holders::parts`] leaves to them.
    pub(crate) fn members_of(&self, id: u32) -> Result<Vec<u32>, Problem> {
        self.0.members_of(id)
    }

    /// Whether the shape is a list: typed `List`, or holding shapes as a list does (code 2 of its `Relationships`).
    pub(crate) fn is_list(&self, id: u32) -> Result<bool, Problem> {
        Ok(self.is_typed_list(id) || !self.0.list_members_of(id)?.is_empty())
    }

    /// Whether the shape's `User.msvStructureType` says `List`, whatever it holds ([`Holders::is_list`] also takes a shape that holds members as a list does and is typed nothing).
    pub(crate) fn is_typed_list(&self, id: u32) -> bool {
        self.0.typed(id) == Some("List")
    }

    /// Whether the shape is the frame of a Cross-Functional Flowchart or of a BPMN pool, with its lists or without them.
    pub(crate) fn is_frame(&self, id: u32) -> Result<bool, Problem> {
        Ok(lists::role(&self.0, id)? == lists::Role::Frame || is_pool_frame(&self.0, id)?)
    }

    /// Whether the shape is the frame of a BPMN pool, with its lists or without them.
    pub(crate) fn is_pool_frame(&self, id: u32) -> Result<bool, Problem> {
        is_pool_frame(&self.0, id)
    }

    /// Whether the shape is a phase of a flowchart or a pool.
    pub(crate) fn is_phase(&self, id: u32) -> Result<bool, Problem> {
        self.0.is_phase(id)
    }

    /// The phases of the page.
    pub(crate) fn phases(&self) -> Result<HashSet<u32>, Problem> {
        let mut out = HashSet::new();
        for id in &self.0.containers {
            if self.is_phase(*id)? {
                out.insert(*id);
            }
        }
        Ok(out)
    }

    /// The shapes `ids` that are no phase of a flowchart or a pool. A phase that a delete or a cut names goes alone, and one that its own lock keeps gives up nothing: what stands in it is its lane's.
    pub(crate) fn but_phases(&self, ids: &[u32]) -> Result<Vec<u32>, Problem> {
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            if !self.is_phase(*id)? {
                out.push(*id);
            }
        }
        Ok(out)
    }

    /// Whether the shape is one of a flowchart's or a pool's own parts: a list of lanes or of phases, a lane or a phase.
    pub(crate) fn is_flowchart_part(&self, id: u32) -> Result<bool, Problem> {
        is_flowchart_part(&self.0, id)
    }

    /// What the container `id` is to a flowchart.
    pub(crate) fn band(&self, id: u32) -> Result<Band, Problem> {
        let page = &self.0;
        Ok(match lists::role(page, id)? {
            lists::Role::Lane => Band::Lane(page.list_of(id)?),
            lists::Role::Phase | lists::Role::Lanes | lists::Role::Phases => Band::Beside,
            lists::Role::Frame => Band::No,
            lists::Role::Other => match page.list_of(id)? {
                Some(list) if page.typed(id) == Some("Container") => Band::Listed(list),
                _ => Band::No,
            },
        })
    }

    /// Whether the shape is a phase or a list of phases, whose delete takes none of the shapes it names.
    pub(crate) fn is_phase_or_phases(&self, id: u32) -> Result<bool, Problem> {
        Ok(matches!(lists::role(&self.0, id)?, lists::Role::Phase | lists::Role::Phases))
    }

    /// The list of lanes and the list of phases of the flowchart or the pool that the shape is a part of, when it has both: they lie over each other.
    pub(crate) fn lanes_and_phases(&self, id: u32) -> Result<Option<(u32, u32)>, Problem> {
        Ok(lists::structure_of(&self.0, id)?.and_then(|structure| structure.phases.map(|phases| (structure.lanes, phases))))
    }

    /// Whose the list `list` is, with the flowchart's own shapes when it is one's.
    pub(crate) fn swimlanes(&self, list: u32) -> Result<Swimlanes, Problem> {
        Flowchart::read(self, list)
    }

    /// The items of the list `id` alone, in the order it names them (code 2 of its `Relationships`): the lanes of a list of lanes. [`Holders::parts`] gives its members as a container
    /// (code 1) too, which a file holds for a shape that stands in one of the lanes.
    pub(crate) fn list_members_of(&self, id: u32) -> Result<Vec<u32>, Problem> {
        self.0.list_members_of(id)
    }

    /// Whether the container keeps what it holds when it is itself kept: a locked container (Lock Container) and one on a locked layer lose no member.
    /// A flowchart's frame keeps nothing of its flowchart by its Lock Container ([`lock_holds`]), which [`Holders::lock_holds`] asks of what it holds besides, and a list of phases keeps no phase by its.
    pub(crate) fn keeps(&self, id: u32) -> Result<bool, Problem> {
        let locked = Settings::read(&self.0, id)?.locked && !is_flowchart_frame(&self.0, id)? && !is_list_of_phases(&self.0, id)?;
        Ok(locked || self.0.on_locked_layer(id)?)
    }

    /// Whether the shape is on a locked layer, which takes no new member.
    pub(crate) fn on_locked_layer(&self, id: u32) -> Result<bool, Problem> {
        self.0.on_locked_layer(id)
    }

    /// Whether Lock Container of `container` holds the shape `id` ([`lock_holds`]).
    pub(crate) fn lock_holds(&self, container: u32, id: u32) -> Result<bool, Problem> {
        lock_holds(&self.0, container, id)
    }

    /// How large the box of the shape `id` is on the page and where it stands in the drawing order (the higher, the nearer the front): what tells the innermost of several containers. `None` for a
    /// shape with no box.
    pub(crate) fn size_and_place(&self, id: u32) -> Result<Option<(f64, usize)>, Problem> {
        let rect = self.0.candidate(id)?.rect;
        Ok(rect.zip(self.0.at(id)).map(|(rect, at)| (rect.area(), at)))
    }

    /// Where the shape `id` is on the page.
    pub(crate) fn shape_ref(&self, id: u32) -> Option<ShapeRef> {
        self.0.shape_ref(id)
    }

    /// The frame of the Cross-Functional Flowchart whose list of lanes `list` is, with that structure's list of phases. `None` for any other shape, for a list in no frame and for
    /// a BPMN pool's frame: a pool that DiaCraft made says so in its own row, and one from a file by the category `Pool` of its frame (M12).
    pub(crate) fn flowchart_of(&self, list: u32) -> Result<Option<(u32, Option<u32>)>, Problem> {
        flowchart_of(&self.0, list)
    }

    /// Whether the shape is a container: typed `Container` or `List`, or holding members.
    pub(crate) fn is_container(&self, id: u32) -> bool {
        self.0.is_container(id)
    }

    /// The containers that hold the shape directly, those on whose edge it sits among them.
    pub(crate) fn containers_of(&self, id: u32) -> Result<Vec<u32>, Problem> {
        self.0.containers_of(id)
    }

    /// Whether the shape `member` sits on an edge of `container`.
    pub(crate) fn on_edge_of(&self, member: u32, container: u32) -> Result<bool, Problem> {
        self.0.attached(member, container)
    }

    /// The two shapes that the connector `id` is glued to, a shape in a group as the outermost group that holds it. `None` for any other shape and for a connector with a loose end.
    pub(crate) fn shapes_joined(&self, id: u32) -> Result<Option<[u32; 2]>, Problem> {
        flow_ties::both_shapes(&self.0, &mut self.1.borrow_mut(), id)
    }

    /// Whether a connector between two shapes of a holder that stays goes when those of `going` do: with both of its shapes it goes, and with one of them unless it has words of its own.
    pub(crate) fn goes_with(&self, id: u32, going: &HashSet<u32>) -> Result<bool, Problem> {
        let Some(ends) = self.shapes_joined(id)? else { return Ok(false) };
        let gone = ends.iter().filter(|end| going.contains(end)).count();
        Ok(gone == 2 || gone == 1 && !self.has_words(id))
    }

    /// Whether the shape shows words of its own.
    fn has_words(&self, id: u32) -> bool {
        self.0.shape_ref(id).is_some_and(|at| worded::has_words(&Resolver::new(self.0.doc), &at))
    }

    /// Whether the shape stands in a container or a list.
    pub(crate) fn stands_in_one(&self, id: u32) -> Result<bool, Problem> {
        Ok(!self.0.containers_of(id)?.is_empty() || self.0.list_of(id)?.is_some())
    }
}
