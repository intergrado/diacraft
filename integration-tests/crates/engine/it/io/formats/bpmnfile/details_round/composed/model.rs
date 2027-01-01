//! The files of `settings_round::composed` with details on every other of their elements, and with root elements that those name.

use diacraft_bpmn::schema::{Kind, element};
use diacraft_container::xml::{El, Node, parse};

use super::maker::{Maker, OF_PROCESS, Targets};
use crate::io::formats::bpmnfile::settings_round::composed::maker::Wanted;
use crate::io::formats::bpmnfile::settings_round::composed::model;
use crate::io::formats::bpmnfile::settings_round::everything;

const INSTANCE: &str = "http://www.w3.org/2001/XMLSchema-instance";
const TYPES: &str = "urn:example:types";

/// The elements that may be called by an id which no row of the drawing holds.
const WITHOUT_A_ROW: [&str; 7] = [
    "conditionExpression",
    "dataState",
    "messageEventDefinition",
    "multiInstanceLoopCharacteristics",
    "participantMultiplicity",
    "signalEventDefinition",
    "standardLoopCharacteristics",
];

/// What stands in one process, by the process. A reference to such a thing leads to no other process.
const OF_ONE: [(&str, &[&str]); 2] = [("Proc1", &["Prop", "In", "InSet", "OutSet", "Step1_1", "Data1"]), ("Proc2", &["Step2_1"])];

struct Details {
    maker: Maker,
    /// How many elements have some.
    count: usize,
}

impl Details {
    /// Gives details to every other element of the model in `el`, and to `el` itself.
    fn dress(&mut self, el: &mut El) {
        for child in &mut el.children {
            // What other programs have, and what a diagram shows, has a prefix, a namespace of its own or stands in an extension.
            if let Node::El(child) = child
                && (!child.name.contains(':') || child.is("BPMNDiagram"))
                && child.attr("xmlns").is_none()
                && element(child.local()).is_some()
                && child.name != "extensionElements"
            {
                let all = self.maker.targets.clone();
                match child.local() {
                    "process" => stay_in(&mut self.maker.targets, child.attr("id").unwrap_or_default()),
                    "startEvent" => wait_for_no_link(&mut self.maker.targets),
                    _ => {}
                }
                self.dress(child);
                self.maker.targets = all;
            }
        }
        if el.name == "conditionExpression" {
            el.children.push(Node::Text("x > 1".to_owned()));
        }
        let named = named_in(el.attr("id").unwrap_or_default());
        if self.maker.chance(2) && named.is_empty() {
            return;
        }
        let may_have_id = WITHOUT_A_ROW.contains(&el.name.as_str()) || el.name == "timerEventDefinition";
        let made = self.maker.details(el, may_have_id);
        self.count += usize::from(!made.attrs.is_empty() || !made.children.is_empty());
        for (name, value) in made.attrs {
            // The default namespace is the model's in the whole file, and the root declares the prefixes of the types.
            if name == "xsi:type" {
                el.set_attr(&name, value.trim_start_matches("bpmn:"));
            } else if !name.starts_with("xmlns") {
                el.set_attr(&name, &value);
            }
        }
        el.children.extend(made.children);
        if !named.is_empty() {
            // A process has one of these alone.
            el.children.retain(|child| !matches!(child, Node::El(child) if child.is("ioSpecification")));
            el.children.extend(named.iter().map(|text| {
                let declared = text.replacen(' ', r#" xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" "#, 1);
                Node::El(parse(declared.as_bytes()).unwrap())
            }));
        }
        in_order(el);
    }
}

/// The file of `seed`, what its drawing keeps of the settings of other programs, and how many of its elements have details.
pub(super) fn file(seed: u64) -> (El, Wanted, usize) {
    let (mut root, wanted) = model::file(seed);
    let mut details = Details { maker: Maker::of(seed, targets(&root)), count: 0 };
    let roots = details.maker.roots();
    root.set_attr("xmlns:ty", TYPES);
    root.set_attr("xmlns:xsi", INSTANCE);
    details.dress(&mut root);
    // A file that DiaCraft writes is called after the drawing, whatever the file before it was called.
    root.attrs.retain(|(name, _)| name != "name");
    let roots = roots.into_iter().flat_map(|root| root.settings.parts).filter_map(|part| part.details);
    root.children.extend(roots.flat_map(|details| details.children));
    in_order(&mut root);
    (root, wanted, details.count)
}

/// What of the file `root` a reference may lead to. The process, the collaboration and the resource get what others name in them.
fn targets(root: &El) -> Targets {
    let ids: Vec<&str> = everything(root).into_iter().filter_map(|el| el.attr("id")).collect();
    let there = |of: &[&'static str]| of.iter().copied().filter(|id| ids.contains(id)).collect::<Vec<_>>();
    let beside = |of: &str, id: &'static str| if ids.contains(&of) { vec![id] } else { Vec::new() };
    vec![
        (Kind::Activity, there(&["Step1_1", "Step2_1"])),
        (Kind::Any, vec!["Prop", "In"]),
        (Kind::Collaboration, there(&["Co"])),
        (Kind::CorrelationKey, beside("Co", "Key")),
        (Kind::Data, [vec!["Prop", "In"], there(&["Data1"])].concat()),
        (Kind::InputSet, vec!["InSet"]),
        (Kind::MessageFlow, there(&["Letter"])),
        (Kind::OutputSet, vec!["OutSet"]),
        (Kind::Participant, there(&["Pool1", "Pool2"])),
        (Kind::Process, there(&["Proc1"])),
        (Kind::Resource, there(&["Res"])),
        (Kind::ResourceParameter, beside("Res", "Param")),
    ]
}

/// Leaves in `targets` what the process `process` may name.
fn stay_in(targets: &mut Targets, process: &str) {
    for (_, ids) in targets {
        ids.retain(|id| OF_ONE.iter().all(|(of, held)| *of == process || !held.contains(id)));
    }
}

/// Leaves in `targets` what a start event may name. Its shape has no mark for a link, so that the drawing does not say that it is one.
fn wait_for_no_link(targets: &mut Targets) {
    for (_, ids) in targets.iter_mut().filter(|(kind, _)| *kind == Kind::EventDefinition) {
        ids.retain(|id| *id != "Root_linkEventDefinition");
    }
}

/// What others name in the element `id`, which has it whatever the maker gives it.
fn named_in(id: &str) -> &'static [&'static str] {
    match id {
        "Proc1" => &OF_PROCESS,
        "Co" => &[r#"<bpmn:correlationKey id="Key"/>"#],
        "Res" => &[r#"<bpmn:resourceParameter id="Param"/>"#],
        _ => &[],
    }
}

/// Puts the children of `el` in the order of the schema. What it does not know, such as a diagram, stands last.
fn in_order(el: &mut El) {
    let kind = element(el.local()).unwrap();
    let place = |child: &Node| match child {
        Node::El(child) if !child.name.starts_with("pd:") => kind.child(child.local()).map_or(usize::MAX, |(at, _)| at),
        Node::El(_) => usize::MAX,
        _ => 0,
    };
    el.children.sort_by_key(place);
}
