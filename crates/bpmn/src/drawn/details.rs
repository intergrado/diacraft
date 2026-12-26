//! Which technical details of the standard each shape, connector, pool and page holds: those of its element and of what stands behind that, less what the drawing says by itself.
//!
//! A name that the file gives twice is kept beside what the drawing gives for it, when that is something else.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::xml::El;

use super::Shown;
use super::ids::Stands;
use crate::kept::{Answer, Detail, Entry, Unless};
use crate::model::{Of, Page, Settings};
use crate::raw::{Origin, Owner, Raw, RawDiagram};
use crate::resolve::Model;
use crate::several::{SEVERAL, is_several};

/// What all pages together show, which decides what a shape holds.
struct Around {
    /// The data associations that a line shows.
    lines: HashSet<*const El>,
    /// For each process, the first page that shows it and whether another does.
    shows: HashMap<usize, (usize, bool)>,
}

/// A shape whose details are looked for.
#[derive(Clone, Copy)]
struct Shape {
    /// Its node, by its place in the file's list.
    node: usize,
    /// Whether a call activity leads to a page that shows what it calls.
    leads: bool,
}

impl Around {
    /// Whether a page shows the process at `process` that is not the one at `own`.
    fn is_elsewhere(&self, process: usize, own: usize) -> bool {
        self.shows.get(&process).is_some_and(|(first, has_other)| *first != own || *has_other)
    }
}

impl<'a> Model<'a> {
    /// Gives each shape of `pages` its details, now that it is known which lines are drawn and which pages show what a call calls.
    pub(super) fn give_nodes(&mut self, pages: &mut [Page], shown: &Shown) {
        let mut around = Around { lines: self.raw.kept.lines(|flow| shown.lines.contains(&flow)), shows: HashMap::new() };
        for (at, page) in pages.iter().enumerate() {
            for process in &page.processes {
                around.shows.entry(*process).and_modify(|(first, has_other)| *has_other |= *first != at).or_insert((at, false));
            }
        }
        for (at, page) in pages.iter_mut().enumerate() {
            for node in &mut page.nodes {
                let shape = Shape { node: node.number, leads: node.calls.is_some_and(|process| around.is_elsewhere(process, at)) };
                node.settings = self.node_details(shape, std::mem::take(&mut node.settings), &around);
            }
        }
    }

    /// `settings` with the details of the message at `at`, which an envelope shows.
    pub(super) fn message_details(&mut self, at: usize, settings: Settings) -> Settings {
        self.node_details(Shape { node: at, leads: false }, settings, &Around { lines: HashSet::new(), shows: HashMap::new() })
    }

    /// `settings` with the details of `shape`.
    fn node_details(&mut self, shape: Shape, settings: Settings, around: &Around) -> Settings {
        let Some(node) = self.raw.nodes.get(shape.node).filter(|_| self.raw.kept.has_details()) else { return settings };
        let (name, origin) = (Arc::clone(&node.name), node.origin);
        let object = self.object_of(node);
        let called = node.refers.filter(|refers| origin == Origin::Step && matches!(self.raw.owner(refers), Some(Owner::GlobalTask(_))));
        let is_lent = self.lent.contains(&shape.node);
        let Raw { nodes, kept, behind, .. } = &mut self.raw;
        let mut entry = Entry::of(settings);
        if let Some(node) = nodes.get(shape.node) {
            if origin == Origin::Message {
                kept.roots.show(node.id);
            }
            let has_all_lines = kept.are_lines(&node.settings, &around.lines);
            let is_object = matches!(origin, Origin::DataObject | Origin::DataStore);
            kept.give_details(&mut entry, &node.settings, Some, |of, detail| match (of, detail.unless, detail.name) {
                (_, Unless::Line(line), _) if around.lines.contains(&line) => Answer::Drops,
                (_, Unless::Made, _) if has_all_lines => Answer::Drops,
                // The shape is that of the object itself, and no reference stands for it.
                (Of::Element, _, "name") if is_object => Answer::Drops,
                (Of::Element, _, "dataState") if origin == Origin::DataObject => Answer::Drops,
                (Of::Element, _, "calledElement") if shape.leads => Answer::Drops,
                (Of::Definition { .. }, _, "name") => detail.beside(&name),
                _ => Answer::Takes,
            });
        }
        if let Some(object) = object.and_then(|object| nodes.get(object)) {
            let is_store = object.origin == Origin::DataStore;
            let as_behind = |of| (of == Of::Element).then_some(Of::Behind);
            kept.give_details(&mut entry, &object.settings, as_behind, |_, detail| match detail.name {
                "name" if is_store => detail.beside(&name),
                // DiaCraft gives a data object no name by itself, so the file's is kept even when the reference says it too.
                "name" => Answer::TakesBeside(Arc::clone(&name)),
                "dataState" if is_lent => Answer::Drops,
                _ => Answer::Takes,
            });
        }
        if let Some(place) = called.and_then(|called| behind.get(called.id?)) {
            kept.give_details(&mut entry, &[*place], Some, |_, detail| if detail.name == "name" { detail.beside(&name) } else { Answer::Takes });
        }
        kept.close(entry)
    }

    /// `settings` with the details of the flow at `at`, whose connector shows an envelope when `has_envelope` says so.
    pub(super) fn link_details(&mut self, at: usize, settings: Settings, has_envelope: bool) -> Settings {
        let Raw { flows, kept, .. } = &mut self.raw;
        let mut entry = Entry::of(settings);
        if let Some(flow) = flows.get(at) {
            kept.give_details(&mut entry, &flow.settings, Some, |_, detail| match (detail.unless, detail.name) {
                (Unless::Noted, _) => Answer::Drops,
                (_, "messageRef") if has_envelope => Answer::Drops,
                _ => Answer::Takes,
            });
        }
        kept.close(entry)
    }

    /// `settings` with the details of the data associations at `associations`, which data on a sequence flow stands for, each with the part that it is. Such a line has no notes, so theirs are
    /// details too.
    pub(super) fn data_details(&mut self, associations: &[(usize, Of)], settings: Settings) -> Settings {
        let Raw { flows, kept, .. } = &mut self.raw;
        let mut entry = Entry::of(settings);
        for (at, part) in associations {
            if let Some(flow) = flows.get(*at) {
                kept.give_details(&mut entry, &flow.settings, |of| (of == Of::Element).then_some(*part), |_, _| Answer::Takes);
            }
        }
        kept.close(entry)
    }

    /// `settings` with the details of the lane at `at`.
    pub(super) fn lane_details(&mut self, at: usize, settings: Settings) -> Settings {
        let Raw { lanes, kept, .. } = &mut self.raw;
        let mut entry = Entry::of(settings);
        if let Some(lane) = lanes.get(at) {
            kept.give_details(&mut entry, &lane.settings, Some, |_, _| Answer::Takes);
        }
        kept.close(entry)
    }

    /// `settings` with the details of the pool of the process at `process` for the participant at `participant`. Its frame says the name of the process and whether it is public or private, and a
    /// pool made for lanes has the notes of the process.
    pub(super) fn pool_details(&mut self, participant: Option<usize>, process: Option<usize>, settings: Settings, shown: &Shown) -> Settings {
        let Raw { participants, processes, kept, .. } = &mut self.raw;
        let mut entry = Entry::of(settings);
        if let Some(one) = participant.and_then(|at| participants.get(at)) {
            kept.give_details(&mut entry, &one.settings, Some, |of, detail| match (of, detail.name) {
                (Of::Multiplicity, "maximum") if detail.value().is_some_and(is_several) => Answer::TakesBeside(SEVERAL.into()),
                _ => Answer::Takes,
            });
        }
        if let Some((at, one)) = process.and_then(|at| Some((at, processes.get(at)?))) {
            let has_notes = participant.is_none() || shown.paged.contains(&at);
            kept.give_details(&mut entry, &one.settings, Some, |of, detail| match (of, detail.unless, detail.name) {
                (Of::Process, _, "name" | "processType") => Answer::Drops,
                (Of::Process, Unless::Noted, _) if has_notes => Answer::Drops,
                _ => Answer::Takes,
            });
        }
        kept.close(entry)
    }

    /// `settings` with the details of the page of `diagram`, when it has one, for what the page stands for. The page has the notes of what the plane names, or those of the diagram of a
    /// sub-process, and the name of the diagram.
    pub(super) fn page_details(&mut self, diagram: Option<&RawDiagram<'_>>, stands: Stands, settings: Settings, shown: &Shown) -> Settings {
        let is_inside = diagram.is_some_and(|diagram| self.plane_element(diagram).is_some());
        let name: Arc<str> = diagram.map(|diagram| diagram.name.trim().into()).unwrap_or_default();
        let Raw { collaborations, processes, kept, .. } = &mut self.raw;
        let mut entry = Entry::of(settings);
        if let Some(diagram) = diagram {
            kept.give_details(&mut entry, &diagram.settings, Some, |_, detail| match detail.name {
                "documentation" if is_inside => Answer::Drops,
                _ => Answer::Takes,
            });
        }
        if let Some((at, one)) = stands.collaboration.and_then(|at| Some((at, collaborations.get(at)?))) {
            let has_notes = shown.documented.contains(&at);
            let answer = |detail: &Detail<'_>| if has_notes && detail.unless == Unless::Noted { Answer::Drops } else { Answer::Takes };
            kept.give_details(&mut entry, &one.settings, Some, |_, detail| answer(detail));
        }
        if let Some((at, one)) = stands.process.and_then(|at| Some((at, processes.get(at)?))) {
            let has_notes = shown.paged.contains(&at);
            kept.give_details(&mut entry, &one.settings, Some, |of, detail| match (of, detail.unless, detail.name) {
                (Of::Process, _, "name") => detail.beside(&name),
                (Of::Process, Unless::Noted, _) if has_notes => Answer::Drops,
                _ => Answer::Takes,
            });
        }
        kept.close(entry)
    }
}
