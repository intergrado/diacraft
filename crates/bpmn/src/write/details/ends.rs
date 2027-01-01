//! What a data association that a line shows ends on. At the activity or the event it names the input, the output or the property that the opened file named, when that is still
//! there. For any other the writer makes an input or an output, and a kept `ioSpecification` or set gets it.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::{El, Node};

use super::detail::What;
use super::inner::Leads;
use super::own::Facts;
use super::plan::Plan;
use super::references::{Asked, Entry, Scope, Target};
use super::settle::Answer;
use crate::schema::element;
use crate::write::ids::made_for;
use crate::write::model::{Key, Text};
use crate::write::part::{Part, Place};
use crate::write::room::Ports;
use crate::write::settings::holder;

/// A data association that a line shows.
#[derive(Clone, Copy)]
pub(super) struct Line {
    /// Its element, and that of the input or the output that the writer makes for it.
    pub(super) own: Place,
    pub(super) port: Place,
    /// Whether it brings data into the activity or the event.
    pub(super) is_input: bool,
    /// The flow node and the data that the line ends on.
    pub(super) node: Key,
    pub(super) data: Key,
}

/// What the details of the data associations say of their ends, and where the inputs and the outputs go that the writer makes for the others.
#[derive(Default)]
pub(super) struct Ends {
    all: Vec<End>,
    /// What says how one certain thing goes into another, by the detail that names one of the two. It does not stand without that.
    with: HashMap<usize, Vec<usize>>,
    /// The inputs and outputs that a kept `ioSpecification` or a kept set gets, by the number of that detail, each with its id and whether it is an input.
    added: HashMap<usize, Vec<(Text, bool)>>,
    ports: Ports,
}

/// The end of a data association at its activity or event.
struct End {
    line: Line,
    /// The detail of the line that names it.
    named: Option<usize>,
    /// The input or the output that the writer made for the line in an earlier file, by its number among the elements in the details.
    earlier: Option<usize>,
}

/// The details of one line that say something of its data association, by their numbers.
#[derive(Default)]
struct Said {
    /// What names data, and what names something of the activity or the event.
    data: Vec<usize>,
    node: Vec<usize>,
    /// What becomes of the data on its way.
    how: Vec<usize>,
}

/// What of the details of the lines is seen to, before every other word is looked up.
#[derive(Default)]
pub(super) struct Seen {
    /// The details that name an end. Where they lead is known.
    pub(super) ends: HashSet<usize>,
    /// Those that say how one certain thing goes into another, where one of the two is something else now.
    pub(super) fallen: Vec<usize>,
}

impl<'a> Plan<'_, 'a> {
    /// Finds what the details of the lines name at both ends of each data association.
    pub(super) fn find_ends(&mut self, facts: &Facts<'a>) -> Seen {
        let mut seen = Seen::default();
        let mut said: HashMap<Place, Said> = HashMap::new();
        for (number, piece) in self.pieces.iter().enumerate().filter(|(_, piece)| piece.root().is_none()) {
            let line = self.asked.visits.get(piece.visit).and_then(|visit| facts.line(visit.at));
            let (Some(line), What::Child { el, .. }) = (line, piece.detail.what) else { continue };
            let said = said.entry(line.own).or_default();
            match el.local() {
                "sourceRef" if line.is_input => said.data.push(number),
                "targetRef" if line.is_input => said.node.push(number),
                "sourceRef" => said.node.push(number),
                "targetRef" => said.data.push(number),
                "transformation" | "assignment" => said.how.push(number),
                _ => {}
            }
        }
        let earlier = self.earlier(facts);
        for line in &facts.lines {
            let named = said.remove(&line.own).and_then(|said| self.end(line, &said, &mut seen));
            let made = earlier.get(&(line.node, line.is_input)).filter(|_| named.is_none());
            let earlier = made.and_then(|made| made.get(facts.old_id(line)?.as_str()).copied());
            self.ends.all.push(End { line: *line, named, earlier });
        }
        seen
    }

    /// Finds where the details `said` of `line` lead at its two ends. → the detail that names the input, the output or the property at its activity or event.
    fn end(&mut self, line: &Line, said: &Said, seen: &mut Seen) -> Option<usize> {
        let of_data = [(1, Scope::Own(line.data)), (2, Scope::Entry(Entry::Holder(holder(line.data))))];
        let source = self.first(&said.data, &of_data, None);
        let port = self.first(&said.node, &[(1, Scope::Entry(Entry::Holder(holder(line.node))))], Some(line.node));
        let is_whole = source.is_some() && port.is_some();
        let named = port.as_ref().map(|(piece, _)| *piece);
        let ends = [source.as_ref().map(|(piece, _)| *piece).or(said.data.first().copied()), named.or(said.node.first().copied())];
        let further = said.data.iter().chain(&said.node).chain(&said.how).copied().filter(|piece| !ends.contains(&Some(*piece)));
        let further: Vec<usize> = further.collect();
        seen.ends.extend(ends.into_iter().flatten());

        // What the drawing says of the data too is said once, but among several sources it has its place.
        let own = self.asked.ids.part((line.data, Part::Itself));
        let source = source.filter(|(_, target)| is_whole && (said.data.len() > 1 || own != Some(target.id.as_ref())));
        let kept = [source, port].map(|end| end.map(|(piece, target)| self.lead(piece, target)));
        for end in ends.into_iter().flatten().filter(|end| !kept.contains(&Some(*end))) {
            // The writer says it, and nobody is told.
            if let Some(piece) = self.pieces.get_mut(end) {
                piece.is_out = true;
            }
        }
        if is_whole {
            self.ends.with.extend(kept.into_iter().flatten().map(|end| (end, further.clone())));
        } else {
            seen.fallen.extend(further);
        }
        named
    }

    /// The first of the details `pieces`, each of which names one element, that leads to one in `places`, and to which. With `node` it has to be one of this activity or event itself.
    fn first(&mut self, pieces: &[usize], places: &[(u8, Scope)], node: Option<Key>) -> Option<(usize, Target)> {
        for number in pieces {
            let Some((piece, word)) = self.pieces.get(*number).and_then(|piece| Some((piece, piece.detail.walk.words.first()?))) else { continue };
            let Leads::Closed { kind, .. } = word.leads else { continue };
            let asked = Asked { id: &word.says, kind, is_new: piece.is_new, places };
            let Some(target) = self.references.find(&asked).cloned() else { continue };
            let is_it =
                node.is_none_or(|node| self.place_of(&target).is_some_and(|(key, part)| key == node && matches!(part, Part::Itself | Part::Loop)));
            if is_it {
                return Some((*number, target));
            }
        }
        None
    }

    /// The element of the file whose detail `target` is, or stands in.
    fn place_of(&self, target: &Target) -> Option<Place> {
        let piece = self.pieces.get(self.inner.get(target.inner?)?.piece)?;
        self.asked.visits.get(piece.visit).map(|visit| visit.at)
    }

    /// Lets the one word of the detail `piece` lead to `target`. → the detail.
    fn lead(&mut self, piece: usize, target: Target) -> usize {
        if let Some(word) = self.pieces.get(piece).and_then(|one| self.words.get_mut(one.words)) {
            *word = Answer::To(target);
        }
        piece
    }

    /// The inputs and outputs in the details of the activities and events, by the ids of the associations that the writer may have made them for in an earlier file. Such an association comes
    /// without a word of its end, for the writer would say the same.
    fn earlier(&self, facts: &Facts<'a>) -> HashMap<(Key, bool), HashMap<&'a str, usize>> {
        let mut earlier: HashMap<(Key, bool), HashMap<&'a str, usize>> = HashMap::new();
        for piece in self.pieces.iter().filter(|piece| piece.root().is_none()) {
            let Some((node, Part::Itself)) = self.asked.visits.get(piece.visit).map(|visit| visit.at) else { continue };
            if !facts.has_lines(node) {
                continue;
            }
            for (number, inner) in (piece.inner..).zip(&piece.detail.walk.inner) {
                let is_input = inner.el.is("dataInput");
                if let Some(id) = inner.el.attr("id").filter(|_| is_input || inner.el.is("dataOutput")) {
                    let made = earlier.entry((node, is_input)).or_default();
                    made_for(id).for_each(|line| {
                        made.entry(line).or_insert(number);
                    });
                }
            }
        }
        earlier
    }

    /// The details that do not stand without the detail `piece`, which names an end.
    pub(super) fn with_end(&self, piece: usize) -> &[usize] {
        self.ends.with.get(&piece).map(Vec::as_slice).unwrap_or_default()
    }

    /// Finds, of what is left of the details, where the inputs and the outputs go that the writer makes.
    pub(super) fn place_ports(&mut self) {
        // What the activities and the events keep for them, by the side.
        let mut holds: HashMap<(Key, bool), usize> = HashMap::new();
        for (number, piece) in self.pieces.iter().enumerate().filter(|(_, piece)| !piece.is_out && piece.root().is_none()) {
            let visit = self.asked.visits.get(piece.visit).filter(|visit| visit.at.1 == Part::Itself);
            let (Some(visit), What::Child { el, .. }) = (visit, piece.detail.what) else { continue };
            let sides: &[bool] = match el.local() {
                "ioSpecification" => &[true, false],
                "inputSet" => &[true],
                "outputSet" => &[false],
                _ => &[],
            };
            holds.extend(sides.iter().map(|side| ((visit.at.0, *side), number)));
        }
        let (mut ports, mut added): (Ports, HashMap<usize, Vec<(Text, bool)>>) = (Ports::default(), HashMap::new());
        for End { line, named, earlier } in &self.ends.all {
            let is_there = |piece: &usize| self.pieces.get(*piece).is_some_and(|piece| !piece.is_out);
            if named.as_ref().is_some_and(is_there) {
                ports.unwritten.insert(line.port);
                continue;
            }
            let earlier = earlier.and_then(|inner| self.inner.get(inner)).filter(|inner| !inner.is_out && is_there(&inner.piece));
            if let Some(id) = earlier.and_then(|inner| inner.id.as_ref()) {
                ports.unwritten.insert(line.port);
                ports.earlier.insert(line.port, Text::clone(id));
                continue;
            }
            let Some(piece) = holds.get(&(line.node, line.is_input)) else { continue };
            let Some(id) = self.asked.ids.part(line.port) else { continue };
            added.entry(*piece).or_default().push((Text::from(id), line.is_input));
            // An event has its inputs and outputs beside the set, and the writer writes them there.
            if self.pieces.get(*piece).is_some_and(|piece| piece.is_specification()) {
                ports.unwritten.insert(line.port);
            }
        }
        (self.ends.added, self.ends.ports) = (added, ports);
    }

    /// What becomes of the inputs and the outputs that the writer makes, for what is left of the details.
    pub(in crate::write) fn ports(&self) -> Ports {
        self.ends.ports.clone()
    }

    /// Adds the writer's inputs and outputs to `el`, which the detail with the number `piece` is in the file: after those that stand there, and their names to its first set.
    pub(super) fn add_ports(&self, piece: usize, el: &mut El) {
        let Some(added) = self.ends.added.get(&piece) else { return };
        for (side, port, set, name) in [(true, "dataInput", "inputSet", "dataInputRefs"), (false, "dataOutput", "outputSet", "dataOutputRefs")] {
            let ids: Vec<&str> = added.iter().filter(|(_, is_input)| *is_input == side).map(|(id, _)| id.as_ref()).collect();
            if ids.is_empty() {
                continue;
            }
            let named = |id: &&str| El { name: format!("bpmn:{name}"), children: vec![Node::Text((*id).to_owned())], ..El::default() };
            let names = ids.iter().map(named).map(Node::El).collect();
            if el.is(set) {
                put(el, name, names);
                continue;
            }
            let made = |id: &&str| El { name: format!("bpmn:{port}"), attrs: vec![("id".to_owned(), (*id).to_owned())], ..El::default() };
            put(el, port, ids.iter().map(made).map(Node::El).collect());
            let first =
                el.children.iter_mut().find_map(|child| if let Node::El(child) = child { Some(child).filter(|child| child.is(set)) } else { None });
            if let Some(first) = first {
                put(first, name, names);
            }
        }
    }
}

/// Puts `more`, which are called `name`, among the children of `el`: after the last of those that the schema has at their place or before it.
fn put(el: &mut El, name: &str, more: Vec<Node>) {
    let Some(kind) = element(el.local()) else { return };
    let place = |local: &str| kind.child(local).map(|(at, _)| at);
    let own = place(name);
    let last = el.children.iter().rposition(|child| matches!(child, Node::El(child) if place(child.local()) <= own));
    let at = last.map_or(0, |last| last.saturating_add(1));
    el.children.splice(at..at, more);
}
