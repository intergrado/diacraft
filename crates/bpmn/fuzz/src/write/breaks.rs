//! What breaks a file on purpose: a reference names something else or nothing, a number is none, a thing stands twice, or a text is too long. What is left may be a file all the same.

use diacraft_bpmn::write::model::{Artifact, File, Key, Lane, LaneSet, Node, NodeKind, Page, Plane, Row, Scope, Text, Work};

const NUMBERS: [f64; 8] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1e300, 1_000_000.001, 1e15, f64::MIN_POSITIVE, -0.000_49];
/// More than an attribute may hold.
const TOO_LONG: usize = (256 << 10) + 1;
/// More rows than an element may have.
const TOO_MANY: usize = 513;

/// Breaks one thing of `file`: `what` says which kind of thing, `at` which one of them, and `with` what stands there then. A file that has none stays as it is.
pub(super) fn one(file: &mut File, [what, at, with]: [u8; 3]) {
    let (kind, at, key) = (what / 3, usize::from(at), key(with));
    let broken = match what % 3 {
        0 => in_a_process(file, kind, at, key),
        1 => in_a_node(file, kind, at, key),
        _ => on_a_page(file, kind, at, key, with),
    };
    broken.unwrap_or_default();
}

fn in_a_process(file: &mut File, kind: u8, at: usize, key: Key) -> Option<()> {
    let scope = scope(file, at)?;
    match kind % 9 {
        0 => nth(&mut scope.flows, at)?.source = key,
        1 => nth(&mut scope.flows, at)?.target = key,
        2 => nth(&mut scope.flows, at)?.common.key = key,
        3 => {
            let lanes = &mut nth(&mut scope.lanes, 0)?.lanes;
            nth(lanes, at)?.members.push(key);
        }
        4 => {
            let lane = Lane { common: super::recipe::plain(key), members: Vec::new() };
            scope.lanes.push(LaneSet { lanes: vec![lane], ..LaneSet::default() });
        }
        5 => nth(&mut scope.data, at)?.common.key = key,
        6 => {
            let one = nth(&mut scope.nodes, at)?.clone();
            scope.nodes.push(one);
        }
        7 => {
            // An input or an output of a process may stand in no sub-process.
            let data = scope.data.pop()?;
            scope.nodes.iter_mut().filter_map(content).last()?.data.push(data);
        }
        _ => match nth(&mut scope.artifacts, at)? {
            Artifact::Association { source, target, .. } => *if kind < 40 { source } else { target } = key,
            Artifact::Annotation { common, .. } | Artifact::Group { common, .. } => common.key = key,
        },
    }
    Some(())
}

fn in_a_node(file: &mut File, kind: u8, at: usize, key: Key) -> Option<()> {
    let node = nth(&mut scope(file, at)?.nodes, at)?;
    match kind % 10 {
        0 => node.common.key = key,
        1 => node.default = Some(key),
        2 => nth(&mut node.inputs, at)?.data = key,
        3 => nth(&mut node.outputs, at)?.data = key,
        4 => {
            let flow = nth(&mut node.inputs, at)?;
            flow.is_half = !flow.is_half;
        }
        5 => std::mem::swap(&mut node.inputs, &mut node.outputs),
        6 => {
            let role = *nth(&mut node.roles, at)?;
            node.roles.push(role);
        }
        7 => nth(&mut node.roles, at)?.resource = key,
        8 => {
            let row = Row { name: Text::from("n"), ..Row::default() };
            node.common.rows = vec![row; TOO_MANY];
        }
        _ => {
            if let NodeKind::Event { attached_to, .. } = &mut node.kind {
                *attached_to = Some(key);
            } else {
                node.common.name = Text::from("n".repeat(TOO_LONG));
            }
        }
    }
    Some(())
}

fn on_a_page(file: &mut File, kind: u8, at: usize, key: Key, with: u8) -> Option<()> {
    let number = NUMBERS.get(usize::from(with) % NUMBERS.len()).copied()?;
    if kind.is_multiple_of(13) {
        file.pages.iter_mut().for_each(|page| page.page = 1);
        return Some(());
    }
    let page = nth(&mut file.pages, at)?;
    let Page { plane, collaboration, diagram, .. } = page;
    match kind % 13 {
        1 => *plane = Plane::Activity(key),
        2 => *plane = if *plane == Plane::Process { Plane::Collaboration } else { Plane::Process },
        3 => nth(&mut collaboration.as_mut()?.participants, at)?.process = Some(key),
        4 => {
            let flow = nth(&mut collaboration.as_mut()?.flows, at)?;
            *if with < 128 { &mut flow.source } else { &mut flow.target } = key;
        }
        5 => nth(&mut collaboration.as_mut()?.flows, at)?.message = Some(key),
        6 => nth(&mut diagram.shapes, at)?.of = key,
        7 => nth(&mut diagram.shapes, at)?.bounds.width = number,
        8 => {
            let edge = nth(&mut diagram.edges, at)?;
            *if with < 128 { &mut edge.from } else { &mut edge.to } = Some(key);
        }
        9 => nth(&mut diagram.edges, at)?.points.truncate(usize::from(with % 2)),
        10 => nth(&mut diagram.edges, at)?.points.push((number, 0.0)),
        11 => {
            let edge = nth(&mut diagram.edges, at)?;
            edge.names_element = !edge.names_element;
        }
        _ => *if with < 128 { &mut diagram.resolution } else { &mut diagram.page.height } = number,
    }
    Some(())
}

/// What one of the processes of `file` holds.
fn scope(file: &mut File, at: usize) -> Option<&mut Scope> {
    let count = file.pages.iter().map(|page| page.processes.len()).fold(0_usize, usize::saturating_add);
    let at = at.checked_rem(count)?;
    file.pages.iter_mut().flat_map(|page| &mut page.processes).nth(at).map(|process| &mut process.content)
}

/// What the sub-process `node` holds. `None` for any other node.
fn content(node: &mut Node) -> Option<&mut Scope> {
    if let NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } = &mut node.kind { Some(content) } else { None }
}

fn nth<T>(list: &mut [T], at: usize) -> Option<&mut T> {
    let at = at.checked_rem(list.len())?;
    list.get_mut(at)
}

/// A key that something of the file may have, or nothing.
fn key(with: u8) -> Key {
    let shape = u32::from(with / 8);
    match with % 8 {
        0 | 1 => Key::Shape { page: 1, shape },
        2 => Key::Leader { page: 1, shape },
        3 => Key::PoolProcess { page: 1, shape },
        4 => Key::PageProcess(shape),
        5 => Key::Resource(shape),
        6 => Key::Diagram(shape),
        _ => Key::Definitions,
    }
}
