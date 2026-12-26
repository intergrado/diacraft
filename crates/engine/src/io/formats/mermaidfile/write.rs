//! A page as the plain values the Mermaid writer takes: its nodes, subgraphs and links, and what is left out.

mod containers;
mod direction;
mod forms;
mod ids;
mod labels;
mod links;
mod nodes;
mod select;
mod walk;

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Owner, ShapeRef, SheetRef};
use diacraft_mermaid::{Dress, Form, Item, Join, MAX_FILE_BYTES, Page, Stroke};

use self::containers::Ties;
use self::direction::{Place, direction_of};
use self::ids::Ids;
use self::labels::Label;
use self::links::{Ends, glued, line_of};
use self::nodes::{Facts, Masters, Node, builtin, node_of};
use self::select::Selection;
use self::walk::{Seen, Walk, walk};
use crate::draw::names::of_master;
use crate::draw::{HiddenLayers, Problem, Reader, alt_text};
use crate::drawiofile::Written;

/// The most containers around a shape that are walked: more than the 32 levels a flowchart holds.
const MOST_AROUND: usize = 64;

/// What a page gives as a flowchart.
pub(crate) struct Chart {
    pub(crate) page: Page,
    pub(crate) nodes: usize,
    pub(crate) subgraphs: usize,
    /// What was not kept as it is, by class.
    pub(crate) written: Written,
}

/// A node or a subgraph before the items are put in their order.
struct Entry {
    form: Form,
    label: String,
}

/// The connectors of the page that may become links, and the shapes each end is at.
struct Connector {
    /// Its place in the drawing order.
    at: usize,
    ends: Ends,
}

/// The page while it is read.
struct Reading<'a> {
    reader: Reader<'a>,
    walk: Walk<'a>,
    ties: Ties,
    selection: Selection,
    hidden: HiddenLayers,
    /// Where each shape of the walk stands in the drawing order.
    place: HashMap<u32, usize>,
    masters: Masters,
    written: Written,
    /// The bytes of the words read so far.
    bytes: usize,
    entries: HashMap<u32, Entry>,
    /// Of each entry that stands in a container, that container.
    parents: HashMap<u32, u32>,
}

/// The links of the connectors, and the way of each link between two nodes.
type Linked = (Vec<Join>, Vec<(Place, Place)>);

impl<'a> Reading<'a> {
    fn of(doc: &'a Document, page: u32, only: Option<&[u32]>) -> Result<(Reading<'a>, HashMap<u32, Ends>), Problem> {
        let held = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
        let tops: Vec<u32> = held.shapes.iter().filter(|shape| !shape.del).map(|shape| shape.id).collect();
        let ties = Ties::read(doc, page, &tops)?;
        // A group that a connector is glued to, and a container, are one shape.
        let mut whole: HashSet<u32> = held.connects.iter().filter(|connect| connect.is_an_end()).map(|connect| connect.to_sheet).collect();
        whole.extend(ties.holding.iter().chain(&ties.unwritten).copied());
        let walk = walk(page, held.shapes.iter().map(|shape| &**shape), &whole);
        let place = walk.shapes.iter().enumerate().map(|(at, seen)| (seen.shape.id, at)).collect();
        let selection = Selection::of(held, only, &walk.within)?;
        let read = Reading {
            reader: Reader::new(doc),
            walk,
            ties,
            selection,
            hidden: HiddenLayers::of(doc, Owner::Page(page)),
            place,
            masters: Masters::new(),
            written: Written::default(),
            bytes: 0,
            entries: HashMap::new(),
            parents: HashMap::new(),
        };
        Ok((read, glued(held.connects.iter())))
    }

    /// Whether the shape of `seen` is on hidden layers only.
    fn is_hidden(&self, seen: &Seen<'_>) -> bool {
        self.hidden.hides(&self.reader, &SheetRef::Shape(seen.at.clone()), seen.shape)
    }

    /// Whether the copy takes the shape of `seen`.
    fn takes(&self, seen: &Seen<'_>) -> bool {
        self.selection.takes(&self.ties, seen.shape.id, seen.top)
    }

    /// Whether the copy takes the shape `id` of the walk.
    fn takes_at(&self, id: u32) -> bool {
        self.place.get(&id).and_then(|&at| self.walk.shapes.get(at)).is_some_and(|seen| self.takes(seen))
    }

    /// Whether the shape of `seen` is a line with two ends.
    fn is_line(&self, seen: &Seen<'_>) -> bool {
        self.reader.is_one_d(&SheetRef::Shape(seen.at.clone()))
    }

    /// The connectors that are shown and taken, each end at the shape of the page it is on: a copy of a selection takes those named and those between two shapes it takes. The hidden ones are
    /// counted.
    fn connectors(&mut self, glue: &HashMap<u32, Ends>) -> Vec<Connector> {
        let mut out = Vec::new();
        let mut hidden = Vec::new();
        for (at, seen) in self.walk.shapes.iter().enumerate() {
            if self.ties.unwritten.contains(&seen.shape.id) || !self.is_line(seen) {
                continue;
            }
            let ends = glue.get(&seen.shape.id).copied().unwrap_or_default();
            let ends = ends.map(|end| end.map(|to| self.walk.within.get(&to).copied().unwrap_or(to)).filter(|to| self.place.contains_key(to)));
            if !self.takes(seen) && !ends.iter().all(|end| end.is_some_and(|to| self.takes_at(to))) {
                continue;
            }
            if self.is_hidden(seen) {
                hidden.push(case_of(seen, ""));
                continue;
            }
            out.push(Connector { at, ends });
        }
        for case in hidden {
            self.written.note("mermaid_write_hidden_left_out", || case);
        }
        out
    }

    /// Reads each shape that is no line: a node is an entry, a container is given back to be decided, the rest are counted.
    fn shapes(&mut self, joined: &HashSet<u32>) -> Result<Vec<u32>, Problem> {
        let mut containers = Vec::new();
        for at in 0..self.walk.shapes.len() {
            let Some(seen) = self.walk.shapes.get(at) else { break };
            let id = seen.shape.id;
            if self.ties.unwritten.contains(&id) || self.is_line(seen) || !self.takes(seen) {
                continue;
            }
            if self.is_hidden(seen) {
                let case = case_of(seen, "");
                self.written.note("mermaid_write_hidden_left_out", || case);
                continue;
            }
            if self.ties.holding.contains(&id) {
                containers.push(id);
                continue;
            }
            let label = Label::of(&self.reader, &seen.at);
            let facts = Facts { is_joined: joined.contains(&id), is_item: self.ties.items.contains(&id), is_blank: label.is_blank() };
            let master = builtin(self.reader.doc(), seen, &mut self.masters);
            match node_of(&self.reader, seen, master, facts) {
                Node::Shown { form, is_box } => self.enter(at, form, is_box, label)?,
                Node::LeftOut(class) => {
                    let case = case_of(seen, &label.text);
                    self.written.note(class, || case);
                }
            }
        }
        let among: HashSet<u32> = containers.iter().copied().collect();
        let held = self.walk.shapes.iter().filter(|seen| self.entries.contains_key(&seen.shape.id) || among.contains(&seen.shape.id));
        self.parents = held.filter_map(|seen| Some((seen.shape.id, self.ties.holder(seen.top, &among, &self.place)?))).collect();
        cut_circles(&mut self.parents, &containers, &self.place);
        Ok(containers)
    }

    /// Makes the entry of the shape at `at` of the walk, written in `form`, which says `label`.
    fn enter(&mut self, at: usize, form: Form, is_box: bool, label: Label) -> Result<(), Problem> {
        let Some(seen) = self.walk.shapes.get(at) else { return Ok(()) };
        let case = case_of(seen, &label.text);
        let id = seen.shape.id;
        if is_box {
            let case = case.clone();
            self.written.note("mermaid_write_shape_as_box", || case);
        }
        self.count(&label, &case)?;
        self.entries.insert(id, Entry { form, label: label.text });
        Ok(())
    }

    /// Counts what is lost of the words of an entry, and refuses a page whose words alone are more than a flowchart holds.
    fn count(&mut self, label: &Label, case: &str) -> Result<(), Problem> {
        if label.is_cut {
            self.written.note("mermaid_write_label_cut", || case.to_owned());
        }
        if label.is_mixed {
            self.written.note("mermaid_write_text_format_dropped", || case.to_owned());
        }
        self.bytes = self.bytes.saturating_add(label.text.len());
        if self.bytes > MAX_FILE_BYTES {
            let words =
                format!("this page is too large for a Mermaid flowchart: it is larger than the {} KiB a flowchart may hold", MAX_FILE_BYTES / 1024);
            return Err(Problem::failed(words));
        }
        Ok(())
    }

    /// The containers that hold no node become boxes, when they have a title or a connector, and the rest become subgraphs, the deepest first.
    fn box_the_empty(&mut self, containers: &[u32], joined: &HashSet<u32>) -> Result<(), Problem> {
        let mut filled: HashSet<u32> = HashSet::new();
        let nodes: Vec<u32> = self.entries.keys().copied().chain(containers.iter().copied().filter(|id| self.ties.structures.contains(id))).collect();
        for id in nodes {
            self.fill(id, &mut filled);
        }
        let mut order = containers.to_vec();
        order.sort_by_key(|&id| (std::cmp::Reverse(self.around(id).count()), self.place.get(&id).copied()));
        for id in order {
            let Some(&at) = self.place.get(&id) else { continue };
            let label = self.title(at);
            if self.ties.structures.contains(&id) || filled.contains(&id) {
                let case = self.walk.shapes.get(at).map_or_else(String::new, |seen| case_of(seen, &label.text));
                self.count(&label, &case)?;
                self.entries.insert(id, Entry { form: Form::Subgraph, label: label.text });
            } else if !label.is_blank() || joined.contains(&id) {
                self.enter(at, forms::BOX, true, label)?;
                self.fill(id, &mut filled);
            } else if let Some(seen) = self.walk.shapes.get(at) {
                let case = case_of(seen, "");
                self.written.note("mermaid_write_shape_left_out", || case);
            }
        }
        Ok(())
    }

    /// Marks each container around `id` as one that holds something written.
    fn fill(&self, id: u32, filled: &mut HashSet<u32>) {
        for around in self.around(id) {
            if !filled.insert(around) {
                break;
            }
        }
    }

    /// The containers around `id`, the nearest first.
    fn around(&self, id: u32) -> impl Iterator<Item = u32> + '_ {
        std::iter::successors(self.parents.get(&id).copied(), |held| self.parents.get(held).copied()).take(MOST_AROUND)
    }

    /// The words of the heading of the container at `at` of the walk.
    fn title(&self, at: usize) -> Label {
        let Some(seen) = self.walk.shapes.get(at) else { return Label::default() };
        let holder = self.ties.titles.get(&seen.shape.id);
        let member = holder.and_then(|&holder| (0u32..).zip(seen.shape.children.iter()).find(|(_, child)| child.id == holder));
        let mut shape_at: ShapeRef = seen.at.clone();
        shape_at.path.extend(member.map(|(place, _)| place));
        Label::of(&self.reader, &shape_at)
    }

    /// The items in their order: each subgraph before what it holds, and what stands side by side in the drawing order. And where each shape is in them.
    fn items(&self) -> (Vec<Item>, HashMap<u32, usize>) {
        let mut ids = Ids::default();
        let mut names: HashMap<u32, String> = HashMap::new();
        for seen in &self.walk.shapes {
            let id = seen.shape.id;
            if !self.entries.contains_key(&id) {
                continue;
            }
            let master = seen.shape.master.and_then(|master| self.reader.doc().master(master)).map(|master| of_master(master));
            let name = seen.shape.name.as_deref().or(seen.shape.name_u.as_deref());
            names.insert(id, ids.take(name, master.as_deref(), id));
        }
        let keys = self.ties.keys(&self.place);
        let mut beside: HashMap<Option<u32>, Vec<u32>> = HashMap::new();
        for &id in self.entries.keys() {
            let holder = self.around(id).find(|held| self.entries.get(held).is_some_and(|entry| entry.form == Form::Subgraph));
            beside.entry(holder).or_default().push(id);
        }
        // Turned round, so that the first of each list is the first taken from the stack.
        beside.values_mut().for_each(|list| list.sort_by_key(|id| std::cmp::Reverse((keys.get(id).copied(), *id))));
        let mut items = Vec::with_capacity(self.entries.len());
        let mut index = HashMap::with_capacity(self.entries.len());
        let mut open: Vec<(u32, Option<usize>)> = beside.get(&None).into_iter().flatten().map(|&id| (id, None)).collect();
        while let Some((id, parent)) = open.pop() {
            let (Some(entry), Some(name)) = (self.entries.get(&id), names.remove(&id)) else { continue };
            let here = items.len();
            index.insert(id, here);
            items.push(Item { id: name, label: entry.label.clone(), parent, form: entry.form, style: Dress::default() });
            open.extend(beside.get(&Some(id)).into_iter().flatten().map(|&held| (held, Some(here))));
        }
        (items, index)
    }

    /// Whether the entry `id` is a node.
    fn is_node(&self, id: u32) -> bool {
        self.entries.get(&id).is_some_and(|entry| entry.form != Form::Subgraph)
    }

    /// The links of the connectors, in their drawing order, and the way of each link between two nodes, as it is written.
    fn links(&mut self, connectors: &[Connector], index: &HashMap<u32, usize>) -> Result<Linked, Problem> {
        let (mut links, mut ways) = (Vec::new(), Vec::new());
        for connector in connectors {
            let Some(seen) = self.walk.shapes.get(connector.at) else { continue };
            let label = Label::of(&self.reader, &seen.at);
            let case = case_of(seen, &label.text);
            let sheet = SheetRef::Shape(seen.at.clone());
            let Some((from, to, [begin, end])) = self.joins(connector, index) else {
                self.written.note("mermaid_write_connector_left_out", || case);
                continue;
            };
            let line = line_of(&self.reader, &sheet);
            let label = self.label_of_link(label, line.stroke, &case)?;
            if line.is_begin_dropped {
                let case = case.clone();
                self.written.note("mermaid_write_line_end_dropped", || case);
            }
            if self.is_node(begin) && self.is_node(end) {
                // A link with a mark at its begin alone is written from its end to its begin.
                let [first, second] = if line.begin.is_some() && line.end.is_none() { [end, begin] } else { [begin, end] };
                ways.extend(self.middle_of(first).zip(self.middle_of(second)));
            }
            links.push(Join { from, to, stroke: line.stroke, begin: line.begin, end: line.end, label, style: Dress::default() });
        }
        Ok((links, ways))
    }

    /// The items that a connector joins and the shapes they are, when it is a link: both ends at a written shape, and not a container and something inside it.
    fn joins(&self, connector: &Connector, index: &HashMap<u32, usize>) -> Option<(usize, usize, [u32; 2])> {
        let [Some(begin), Some(end)] = connector.ends else { return None };
        let (from, to) = (*index.get(&begin)?, *index.get(&end)?);
        let is_inside = begin != end && (self.around(begin).any(|held| held == end) || self.around(end).any(|held| held == begin));
        (!is_inside).then_some((from, to, [begin, end]))
    }

    /// The words of a link with the line `stroke`: an invisible link holds none.
    fn label_of_link(&mut self, label: Label, stroke: Stroke, case: &str) -> Result<String, Problem> {
        if stroke == Stroke::Invisible {
            if !label.is_blank() {
                self.written.note("mermaid_write_link_text_dropped", || case.to_owned());
            }
            return Ok(String::new());
        }
        self.count(&label, case)?;
        Ok(label.text)
    }

    /// The middle of the shape `id`.
    fn middle_of(&self, id: u32) -> Option<Place> {
        let seen = self.walk.shapes.get(*self.place.get(&id)?)?;
        middle(&self.reader, &seen.at)
    }

    /// Counts the phases of the swimlanes, each with its title: of a selection, those named and those of a swimlane named.
    fn phases(&mut self) {
        let of_frames = self.ties.swimlanes.iter().filter(|swimlane| swimlane.frame.is_some_and(|frame| self.takes_at(frame)));
        let framed: HashSet<u32> = of_frames.flat_map(|swimlane| swimlane.phases.iter().copied()).collect();
        let taken: Vec<u32> = self.ties.phases.iter().copied().filter(|&id| framed.contains(&id) || self.takes_at(id)).collect();
        for id in taken {
            let seen = self.place.get(&id).and_then(|&at| self.walk.shapes.get(at));
            let case = seen.map_or_else(|| format!("n{id}"), |seen| case_of(seen, &Label::of(&self.reader, &seen.at).text));
            self.written.note("mermaid_write_phase_left_out", || case);
        }
    }
}

/// The page `page` of `doc` as a flowchart, or with `only` the shapes named on it and the connectors among them. A page with no node gives one with none: the caller refuses it.
///
/// # Errors
/// The page is not there or is too large to be read, or a shape named is not on it.
pub(crate) fn chart_of(doc: &Document, page: u32, only: Option<&[u32]>) -> Result<Chart, Problem> {
    let (mut read, glue) = Reading::of(doc, page, only)?;
    let connectors = read.connectors(&glue);
    let joined: HashSet<u32> = connectors.iter().filter(|c| c.ends.iter().all(Option::is_some)).flat_map(|c| c.ends.into_iter().flatten()).collect();
    let containers = read.shapes(&joined)?;
    read.box_the_empty(&containers, &joined)?;
    let (items, index) = read.items();
    let (links, ways) = read.links(&connectors, &index)?;
    read.phases();
    let middles: Vec<Place> =
        read.walk.shapes.iter().filter(|seen| read.is_node(seen.shape.id)).filter_map(|seen| middle(&read.reader, &seen.at)).collect();
    // The title and the description are of the whole page.
    let alt = if read.selection.is_whole_page() { Some(alt_text::read(doc, &alt_text::locate(doc, &alt_text::Target::Page(page))?)) } else { None };
    let (title, description) = alt.map_or_else(Default::default, |alt| (alt.title.text, alt.description.text));
    let nodes = items.iter().filter(|item| item.form != Form::Subgraph).count();
    let subgraphs = items.len() - nodes;
    let direction = direction_of(&ways, &middles);
    let page = Page { direction, title, description, items, links };
    Ok(Chart { page, nodes, subgraphs, written: read.written })
}

/// The words a case of the summary names the shape of `seen` by: what it says, else its name, else its number.
fn case_of(seen: &Seen<'_>, text: &str) -> String {
    let name = seen.shape.name.as_deref().or(seen.shape.name_u.as_deref());
    let said = Some(text.trim()).filter(|text| !text.is_empty());
    said.or(name).map_or_else(|| format!("n{}", seen.shape.id), str::to_owned)
}

/// The middle of the shape at `at` on the page, in drawing units with y up. `None` when it is at no place.
fn middle(reader: &Reader<'_>, at: &ShapeRef) -> Option<Place> {
    let (x, y) = reader.corners(at).iter().fold((0.0, 0.0), |(x, y), corner| (x + corner.0 / 4.0, y + corner.1 / 4.0));
    (f64::is_finite(x) && f64::is_finite(y)).then_some((x, y))
}

/// Takes away each circle of containers that hold one another: the one of a circle that comes first in the drawing order stands in nothing.
fn cut_circles(parents: &mut HashMap<u32, u32>, containers: &[u32], place: &HashMap<u32, usize>) {
    let mut done: HashSet<u32> = HashSet::new();
    for &start in containers {
        let (mut path, mut on_path) = (Vec::new(), HashSet::new());
        let mut next = Some(start);
        while let Some(id) = next.filter(|id| !done.contains(id)) {
            if !on_path.insert(id) {
                let first = path.iter().skip_while(|&&held| held != id).copied().min_by_key(|held| place.get(held).copied());
                if let Some(first) = first {
                    parents.remove(&first);
                }
                break;
            }
            path.push(id);
            next = parents.get(&id).copied();
        }
        done.extend(path);
    }
}
