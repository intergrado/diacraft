//! What holds for the technical details of the standard that a reading keeps: each is one that its element may have, in the form of the schema and inside the
//! limits, and none is an element that a drawing shows. A name of a root element leads to one that is there, and never round in a ring.

use diacraft_bpmn::model::{Measure, NamedRoot, Of, Part, Root, RootRef, Settings, measure};
use diacraft_bpmn::schema::{Element, element, test_child};
use diacraft_bpmn::{Drawing, KEEP_LIMITS};
use diacraft_container::xml::{El, Node};

/// The one attribute of details that has a prefix, and what it says.
const PLAIN_TYPE: (&str, &str) = ("xsi:type", "bpmn:tExpression");

/// The children that are details though a drawing has a home for them: a text in the richer form that the file gave it, and a data object that nothing refers to.
const MORE: [&str; 4] = ["dataObject", "documentation", "script", "text"];

/// How often one root element may lead to the next.
const MOST_STEPS: usize = 4;

/// What holds for the details of each entry of a drawing, `settings`, and for its root elements.
pub(super) fn check(settings: &[Settings], roots: &[Root]) {
    for held in settings.iter().chain(roots.iter().map(|root| &root.settings)) {
        held.parts.iter().for_each(check_part);
        assert!(held.names.iter().all(|named| place(named).is_some_and(|at| at < roots.len())), "a name leads to no root element");
    }
    for Root { id, settings, .. } in roots {
        let [Part { of: Of::Root, details: Some(details), .. }] = settings.parts.as_slice() else { panic!("a root element without its element") };
        let mut held = details.elements();
        let is_whole = held.next().is_some_and(|el| el.attr("id").map(str::trim).unwrap_or_default() == id.as_ref()) && held.next().is_none();
        assert!(is_whole && !details.attrs.iter().any(|(name, _)| !is_declaration(name)), "a root element is its one detail");
    }
    let mut open: Vec<usize> = (0..roots.len()).collect();
    for _ in 0..=MOST_STEPS {
        let waiting = open.clone();
        let leads = |at: &usize| roots.get(*at).is_some_and(|root| root.settings.names.iter().filter_map(place).any(|at| waiting.contains(&at)));
        open.retain(leads);
    }
    assert!(open.is_empty(), "the root elements {open:?} lead round in a ring");
}

fn place(named: &NamedRoot) -> Option<usize> {
    if let RootRef::Place(at) = named.root { Some(at) } else { None }
}

fn check_part(part: &Part) {
    let Some(details) = &part.details else {
        assert!(part.was.is_none() && part.beside.is_none(), "a part without details says where they are from");
        return;
    };
    assert!(part.was.is_some() == matches!(part.of, Of::Element | Of::Behind), "{:?} says {:?}", part.of, part.was);
    let kinds: Vec<&Element> = kinds(part.of, part.was.as_deref()).iter().filter_map(|name| element(name)).collect();
    let said = || details.attrs.iter().filter(|(name, _)| !is_declaration(name));
    assert!(details.name == "details" && (said().next().is_some() || !details.children.is_empty()), "details that say nothing");
    for (name, value) in said() {
        let is_known = kinds.iter().filter_map(|kind| kind.detail(name).or_else(|| kind.attribute(name).filter(|_| name == "id")));
        let is_plain = part.of == Of::Condition && (name.as_str(), value.as_str()) == PLAIN_TYPE;
        assert!(is_plain || is_known.into_iter().any(|known| known.form.fits(value)), "{name} is no detail of {:?}", part.of);
        assert!(Measure::of_attribute(name, value, &KEEP_LIMITS).is_ok(), "an attribute past a limit");
    }
    for node in &details.children {
        let Node::El(child) = node else { panic!("something among the details that is none") };
        let place = kinds
            .iter()
            .find_map(|kind| kind.detail_child(child.local()).or_else(|| kind.child(child.local()).filter(|_| MORE.contains(&child.local()))));
        assert!(place.is_some_and(|(_, place)| test_child(child, place).is_ok()), "{} is no detail of {:?}", child.name, part.of);
        assert!(child.prefix() == "bpmn" && measure(node, &KEEP_LIMITS).is_ok(), "an element past a limit");
    }
}

/// The names of the elements of the file that a part `of` its holder may stand on. `was` is the name that the part tells.
pub(super) fn kinds(of: Of, was: Option<&str>) -> Vec<String> {
    let names: &[&str] = match of {
        Of::Element | Of::Behind => return was.map(str::to_owned).into_iter().collect(),
        Of::Definition { .. } => {
            let kind = of.kind_word().unwrap_or_default();
            let kind = if kind == "Compensation" { "compensate".to_owned() } else { kind.to_lowercase() };
            return vec![format!("{kind}EventDefinition")];
        }
        Of::Multiplicity => &["participantMultiplicity"],
        Of::Diagram => &["BPMNDiagram"],
        Of::Collaboration => &["collaboration"],
        Of::Process => &["process"],
        Of::Lanes => &["laneSet"],
        Of::Loop => &["multiInstanceLoopCharacteristics", "standardLoopCharacteristics"],
        Of::State => &["dataState"],
        Of::Condition => &["conditionExpression"],
        Of::Output => &["dataOutputAssociation"],
        Of::Input => &["dataInputAssociation"],
        Of::Root => &["definitions"],
        Of::Plane | Of::Shape | Of::Label => &[],
    };
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The root elements of `drawing`, taken out of it.
pub(super) fn take(drawing: &mut Drawing) -> Vec<Root> {
    std::mem::take(&mut drawing.roots)
}

/// Whether every name in `details` has a prefix that is declared beside it or round it, or none.
pub(super) fn stand_alone(details: &El) -> bool {
    super::settings::is_bound(&El { children: Vec::new(), ..details.clone() }, &[])
        && details.elements().all(|child| super::settings::is_bound(child, &[]))
}

fn is_declaration(name: &str) -> bool {
    name == "xmlns" || name.starts_with("xmlns:")
}
