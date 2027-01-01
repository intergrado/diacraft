//! The law of the simulation data for any markup and any row of edits. The crate's tests include this file (`integration-tests/crates/bpsim/it/fuzz.rs`).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::panic, reason = "a broken law must fail the run")]

use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use diacraft_bpsim::{
    Activity, Asker, BPSIM_URN, Changes, Fate, MAX_ENTRIES, MAX_SCENARIOS, Name, Need, Needs, Reading, Simulation, Value, join, read,
};
use diacraft_container::xml::parse;
use diacraft_doc::{RawAttrs, RawElement, RawNode};
use diacraft_sheetxml::passthrough::raw_element;
use diacraft_sim::{Distribution, How, Level, Span, TimeUnit, Timing};

/// The markup that a byte below its number stands for: an element that opens (`<name attributes`), one that is whole, or something else.
const WORDS: &[&str] = &[
    "<b:Scenario id=\"S1\"",
    "<b:Scenario id=\"S2\" name=\"Two\" inherits=\"S1\"",
    "<b:Scenario id=\"S3\" inherits=\"S2\" modified=\"2026-01-05T08:00:00Z\"",
    "<b:Scenario id=\"S1\" inherits=\"S3\"",
    "<b:Scenario id=\"R\" result=\"S1\"",
    "<b:ScenarioParameters baseTimeUnit=\"hour\" seed=\"x\"",
    "<b:ScenarioParameters replication=\"7\" baseCurrencyUnit=\"EUR\"",
    "<b:Start",
    "<b:Duration",
    "<b:Warmup",
    "<b:ElementParameters elementRef=\"p0.s1\"",
    "<b:ElementParameters elementRef=\" p0.s2 \" id=\"e\"",
    "<b:ElementParameters elementRef=\"p0.s2.r1\"",
    "<b:ElementParameters elementRef=\"p0.s2.r2\"",
    "<b:ElementParameters elementRef=\"r1\"",
    "<b:ElementParameters",
    "<b:TimeParameters",
    "<b:ControlParameters",
    "<b:ResourceParameters",
    "<b:CostParameters",
    "<b:PriorityParameters",
    "<b:PropertyParameters",
    "<b:ProcessingTime",
    "<b:WaitTime",
    "<b:Probability",
    "<b:Condition",
    "<b:InterTriggerTimer",
    "<b:TriggerCount",
    "<b:Selection",
    "<b:Availability",
    "<b:Quantity",
    "<b:FixedCost",
    "<b:UnitCost",
    "<b:EnumParameter",
    "<b:UserDistribution discrete=\"true\"",
    "<b:UserDistributionDataPoint probability=\"0.5\"",
    "<b:Calendar id=\"night\"",
    "<b:VendorExtension name=\"app.diacraft\"",
    "<b:VendorExtension name=\"acme\"",
    "<dc:scenario level=\"2\"",
    "<a:colour xmlns:a=\"urn:acme\"",
    "<c:Scenario xmlns:c=\"http://www.bpsim.org/schemas/2.0\" id=\"c\"",
    "<b:TimeParameters xmlns:b=\"urn:other\"",
    "=<b:NumericParameter value=\"2\"/>",
    "=<b:NumericParameter value=\"0\" timeUnit=\"s\"/>",
    "=<b:NumericParameter value=\"1000000000000\"/>",
    "=<b:FloatingParameter value=\"0.1\"/>",
    "=<b:FloatingParameter value=\"NaN\"/>",
    "=<b:FloatingParameter value=\"0.7\" validFor=\"night\"/>",
    "=<b:DurationParameter value=\"P1DT2.5S\"/>",
    "=<b:DateTimeParameter value=\"2026-01-05T08:00:00Z\"/>",
    "=<b:BooleanParameter value=\"false\"/>",
    "=<b:ExpressionParameter value=\"b:getResource('r1',2)\"/>",
    "=<b:ExpressionParameter value=\"orResource([getResource('r2',1),getResource('r1',0)])\"/>",
    "=<b:ExpressionParameter value=\"z:getResource('r2',1)\"/>",
    "=<b:NormalDistribution mean=\"4\" standardDeviation=\"1\"/>",
    "=<b:UniformDistribution min=\"4\" max=\"1\" timeUnit=\"day\"/>",
    "=<b:ResultRequest>mean</b:ResultRequest>",
    "=<!--kept-->",
    "= ",
    "=text",
    "/",
    "/",
    "/",
    "/",
    "/",
    "<o:Scenario xmlns:o=\"http://www.bpsim.org/schemas/1.0\" id=\"S1\"",
    "<b:ProcessingTime kpi=\"true\" sla=\"true\"",
    "=<b:NumericParameter value=\"4\" currencyUnit=\"EUR\"/>",
];

/// Whole data that the bytes edit: scenarios as the test vectors have them, with a calendar, requests, another program's extension, needs of both kinds and inheritance.
const VECTORS: [&str; 4] = [
    concat!(
        r#"<x><b:BPSimData xmlns:b="http://www.bpsim.org/schemas/2.0"><b:Scenario id="S1" name="Today" vendor="DiaCraft">"#,
        r#"<b:ScenarioParameters seed="1" baseTimeUnit="min" baseCurrencyUnit="USD"/>"#,
        r#"<b:ElementParameters elementRef="p0.s1"><b:ControlParameters><b:InterTriggerTimer><b:NumericParameter value="1" timeUnit="min"/></b:InterTriggerTimer>"#,
        r#"<b:TriggerCount><b:NumericParameter value="2"/></b:TriggerCount></b:ControlParameters></b:ElementParameters>"#,
        r#"<b:ElementParameters elementRef="p0.s2"><b:TimeParameters><b:ProcessingTime><b:NumericParameter value="60" timeUnit="min"/></b:ProcessingTime></b:TimeParameters>"#,
        r#"<b:CostParameters><b:FixedCost><b:NumericParameter value="3"/></b:FixedCost></b:CostParameters></b:ElementParameters>"#,
        r#"<b:ElementParameters elementRef="r1"><b:ResourceParameters><b:Quantity><b:NumericParameter value="1"/></b:Quantity></b:ResourceParameters>"#,
        r#"<b:CostParameters><b:UnitCost><b:FloatingParameter value="0.1"/></b:UnitCost></b:CostParameters></b:ElementParameters>"#,
        r#"<b:ElementParameters elementRef="p0.s2.r2"><b:ResourceParameters><b:Selection><b:ExpressionParameter value="b:getResource('r2',3)"/></b:Selection></b:ResourceParameters></b:ElementParameters>"#,
        r#"</b:Scenario></b:BPSimData></x>"#
    ),
    concat!(
        r#"<x><!--a--><b:BPSimData xmlns:b="http://www.bpsim.org/schemas/2.0" xmlns:acme="urn:example:acme"><b:Scenario id="S1" name="Base" modified="2026-01-05T08:00:00Z">"#,
        r#"<b:ScenarioParameters baseTimeUnit="hour"><b:Duration><b:DurationParameter value="P5D"/></b:Duration><b:Warmup><b:DurationParameter value="PT4H"/></b:Warmup></b:ScenarioParameters>"#,
        r#"<b:ElementParameters elementRef="p0.s2"><b:TimeParameters><b:ProcessingTime><b:ResultRequest>mean</b:ResultRequest><b:FloatingParameter value="0.5"/>"#,
        r#"<b:FloatingParameter value="0.75" validFor="night"/></b:ProcessingTime></b:TimeParameters><b:PriorityParameters><b:Priority><b:NumericParameter value="2"/></b:Priority>"#,
        r#"</b:PriorityParameters></b:ElementParameters><b:Calendar id="night" name="Night">text</b:Calendar><b:VendorExtension name="acme"><acme:colour rgb="112233"/></b:VendorExtension>"#,
        r#"</b:Scenario></b:BPSimData><!--z--></x>"#
    ),
    concat!(
        r#"<x><b:BPSimData xmlns:b="http://www.bpsim.org/schemas/2.0"><b:Scenario id="S1" inherits="S3"><b:ElementParameters elementRef="p0.s2.r1"><b:ResourceParameters><b:Selection>"#,
        r#"<b:ExpressionParameter value="b:orResource([b:getResource('r1',1),b:getResource('r2',1)])"/></b:Selection></b:ResourceParameters></b:ElementParameters></b:Scenario>"#,
        r#"<b:Scenario id="S2" inherits="S1"><b:ScenarioParameters baseTimeUnit="day"/></b:Scenario><c:Scenario xmlns:c="http://www.bpsim.org/schemas/2.0" id="S3" inherits="S2">"#,
        r#"<c:ElementParameters elementRef="r1"><c:ResourceParameters><c:Availability><c:BooleanParameter value="false"/></c:Availability></c:ResourceParameters>"#,
        r#"<c:CostParameters><c:UnitCost><c:NumericParameter value="4"/></c:UnitCost></c:CostParameters></c:ElementParameters></c:Scenario></b:BPSimData></x>"#
    ),
    concat!(
        r#"<x><o:BPSimData xmlns:o="http://www.bpsim.org/schemas/1.0" xmlns="urn:example:acme"><o:Scenario id="S1"><o:ScenarioParameters baseCurrencyUnit="USD"/>"#,
        r#"<o:ElementParameters elementRef="p0.s2"><o:TimeParameters><o:ProcessingTime kpi="true"><o:NumericParameter value="5"/></o:ProcessingTime></o:TimeParameters>"#,
        r#"<o:CostParameters><o:FixedCost><o:FloatingParameter value="3" currencyUnit="EUR"/></o:FixedCost></o:CostParameters></o:ElementParameters>"#,
        r#"<o:Calendar id="night"/><o:VendorExtension name="acme"><colour/></o:VendorExtension></o:Scenario><o:Scenario id="R" result="S1" inherits="S1"/></o:BPSimData>"#,
        r#"<BPSimData xmlns="http://www.bpsim.org/schemas/2.0" xmlns:bpsim="urn:other"><Scenario id="S1"><ElementParameters elementRef="p0.s2.r1"><ResourceParameters><Selection>"#,
        r#"<ExpressionParameter value="getResource('r1',1)"/></Selection></ResourceParameters></ElementParameters></Scenario></BPSimData></x>"#
    ),
];

/// The elements the edits are of.
const ELEMENTS: [&str; 6] = ["p0.s1", "p0.s2", "p0.s2.r1", "p0.s2.r2", "r1", "p7"];

const SCENARIOS: [&str; 6] = ["S1", "S2", "S3", "R", "c", "S4"];

/// The elements of BPSim that no edit of a value writes into.
const HELD: [&str; 4] = ["Calendar", "ResultRequest", "Scenario", "VendorExtension"];

/// The kinds of a value of a parameter, which this law counts for itself.
const KINDS: [&str; 21] = [
    "NumericParameter",
    "FloatingParameter",
    "DurationParameter",
    "DateTimeParameter",
    "BooleanParameter",
    "StringParameter",
    "EnumParameter",
    "ExpressionParameter",
    "BetaDistribution",
    "BinomialDistribution",
    "ErlangDistribution",
    "GammaDistribution",
    "LogNormalDistribution",
    "NegativeExponentialDistribution",
    "NormalDistribution",
    "PoissonDistribution",
    "TriangularDistribution",
    "TruncatedNormalDistribution",
    "UniformDistribution",
    "UserDistribution",
    "WeibullDistribution",
];

/// The parameters of a scenario itself whose values its settings replace and take out.
const TIMES_OF_A_SCENARIO: [&str; 3] = ["Start", "Duration", "Warmup"];

/// What each prefix stands for where the walk of [`strange`] is.
type Bound = BTreeMap<String, String>;

/// The fuzzer's bytes as choices. After the last every choice is the first one.
struct Choices<'a> {
    bytes: std::slice::Iter<'a, u8>,
}

impl Choices<'_> {
    fn below(&mut self, count: usize) -> usize {
        usize::from(self.bytes.next().copied().unwrap_or(0)) % count.max(1)
    }

    fn of<'c, T>(&mut self, all: &'c [T]) -> &'c T {
        let at = self.below(all.len());
        match all.get(at) {
            Some(one) => one,
            None => panic!("a choice of nothing"),
        }
    }
}

/// Reads what `data` stands for: its bytes as the whole markup of the element, its bytes as edits of a vector, and its words as the content of a `BPSimData`, which the last bytes then edit.
pub fn exercise(data: &[u8]) {
    if let Ok(text) = std::str::from_utf8(data)
        && let Ok(root) = parse(format!("<x>{text}</x>").as_bytes())
    {
        check(raw_element(&root).children, &[]);
    }
    if let Some((vector, edits)) = data.split_first()
        && let Some(vector) = VECTORS.get(usize::from(*vector) % VECTORS.len())
        && let Ok(root) = parse(vector.as_bytes())
    {
        check(raw_element(&root).children, edits);
    }
    let (words, edits) = data.split_at(data.len() - data.len() / 4);
    if let Ok(root) = parse(spelled(words).as_bytes()) {
        check(raw_element(&root).children, edits);
    }
}

/// The markup that `words` stand for, in an element that declares the prefixes.
fn spelled(words: &[u8]) -> String {
    let mut text = "<x><b:BPSimData xmlns:b=\"http://www.bpsim.org/schemas/2.0\" xmlns:dc=\"urn:app.diacraft:extension\">".to_owned();
    let mut open = Vec::new();
    for byte in words.iter().take(4_096) {
        let word = WORDS.get(usize::from(*byte) % WORDS.len()).copied().unwrap_or("/");
        if let Some(whole) = word.strip_prefix('=') {
            text.push_str(whole);
        } else if word == "/" {
            text.extend(open.pop().map(|name| format!("</{name}>")));
        } else if open.len() < 70 {
            text.push_str(word);
            text.push('>');
            open.extend(word.get(1..).and_then(|word| word.split(' ').next()));
        }
    }
    while let Some(name) = open.pop() {
        text.push_str(&format!("</{name}>"));
    }
    text.push_str("</b:BPSimData></x>");
    text
}

/// A drawing's data whose `simulation` element holds `inside`.
fn drawing(inside: Vec<RawNode>) -> RawElement {
    let simulation = RawElement { name: Arc::from("dc:simulation"), attrs: RawAttrs::new(), children: inside };
    RawElement {
        name: Arc::from("dc:Data"),
        attrs: RawAttrs::from_pairs([("xmlns:dc", "urn:app.diacraft:extension")]),
        children: vec![RawNode::Element(simulation)],
    }
}

/// What holds for every content of the element: it is read the same twice, no edit leaves it node for node, and after each edit the data reads as what the edit made of it.
fn check(inside: Vec<RawNode>, edits: &[u8]) {
    check_join(&inside);
    let data = drawing(inside.clone());
    let found = read(&data);
    assert_eq!(found, read(&data), "the same data is read the same");
    let Reading::Data(mut simulation) = found else { return };
    assert_eq!(simulation.clone().into_nodes(), inside, "no edit leaves the tree as it was");
    look(&simulation);
    let mut choices = Choices { bytes: edits.iter() };
    for _ in 0..edits.len().min(12) {
        let before = simulation.clone();
        if edit(&mut simulation, &mut choices) {
            assert_ne!(simulation.clone().into_nodes(), before.into_nodes(), "an edit that says it changed something did");
        } else {
            assert_eq!(simulation, before, "an edit that says it changed nothing did not");
        }
        let nodes = simulation.clone().into_nodes();
        match read(&drawing(nodes.clone())) {
            Reading::Data(again) => assert_eq!(again, simulation, "what an edit made is read as it is"),
            Reading::Nothing => assert!(nodes.is_empty(), "nothing is what holds nothing"),
            Reading::Unreadable(limit) => panic!("an edit made data that is not read: {limit}"),
        }
    }
    look(&simulation);
}

/// What holds for the data of a file, whatever it says and however often it is there: what it becomes is read as it is, every scenario has an id of its own, and all data is taken or
/// refused.
fn check_join(inside: &[RawNode]) {
    let is_data = |el: &&RawElement| el.name.rsplit(':').next() == Some("BPSimData");
    let once = inside.iter().filter_map(|node| if let RawNode::Element(el) = node { Some(el) } else { None }).filter(is_data);
    let data: Vec<RawElement> = once.clone().chain(once).cloned().collect();
    let count = data.len();
    let joined = join("dc", data);
    assert!(joined.refused.len() <= count && joined.dropped.iter().all(|dropped| dropped.count > 0));
    let mut ids: Vec<&str> = joined.simulation.scenarios().iter().map(|head| &*head.id).filter(|id| !id.is_empty()).collect();
    let all = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all, "each scenario has an id of its own");
    look(&joined.simulation);
    let nodes = joined.simulation.clone().into_nodes();
    assert_eq!(nodes.is_empty(), joined.refused.len() == count, "what is not refused is there");
    match read(&drawing(nodes)) {
        Reading::Data(again) => assert_eq!(again, joined.simulation, "what the data became is read as it is"),
        Reading::Nothing => assert_eq!(joined.refused.len(), count, "nothing is what holds nothing"),
        Reading::Unreadable(limit) => panic!("the data of a file became data that is not read: {limit}"),
    }
    check_move(joined.simulation);
}

/// What holds for the data of a file once its names are those of the drawing: it is read as it is, and nothing in it names an element that the drawing lacks.
fn check_move(mut simulation: Simulation) {
    let activity = Activity {
        shapes: vec![(0, 2), (1, 8)],
        responsible: vec![1],
        askers: vec![
            (Asker::Activity, vec!["p0.s2".to_owned()]),
            (Asker::Role(Some(1)), vec!["p0.s2.r1".to_owned()]),
            (Asker::Role(None), vec!["p0.s2.r2".to_owned()]),
        ],
    };
    let resource = |name: &str| match name {
        "r1" => Some(1),
        "Finance" => Some(2),
        _ => None,
    };
    let entries = |element: &str| match element {
        "p0.s1" | "r1" => Fate::To(vec![element.to_owned()]),
        "p0.s2" => Fate::To(vec!["p0.s2".to_owned(), "p1.s8".to_owned()]),
        "p0.s2.r1" => Fate::To(vec!["p0.s2.r1".to_owned(), "p1.s8.r1".to_owned()]),
        _ => Fate::Drop,
    };
    if simulation.move_in(&[activity], &resource, entries).is_err() {
        return;
    }
    look(&simulation);
    for head in simulation.scenarios() {
        let is_known = |element: &str| element == "r1" || ["p0.s1", "p0.s2", "p1.s8"].contains(&element.split(".r").next().unwrap_or_default());
        assert!(simulation.elements_of(&head.id).all(is_known), "an entry names what the drawing has");
    }
    let nodes = simulation.clone().into_nodes();
    match read(&drawing(nodes.clone())) {
        Reading::Data(again) => assert_eq!(again, simulation, "the data in the names of the drawing is read as it is"),
        Reading::Nothing => assert!(nodes.is_empty(), "nothing is what holds nothing"),
        Reading::Unreadable(limit) => panic!("the data of a file became data that is not read: {limit}"),
    }
}

/// Asks for everything there is to ask, and tests what holds for the answers.
fn look(simulation: &Simulation) {
    let heads = simulation.scenarios();
    assert!(heads.len() <= MAX_SCENARIOS && heads.iter().map(|head| head.entries).sum::<usize>() <= MAX_ENTRIES);
    for head in heads {
        let Some(settings) = simulation.settings(&head.id) else { panic!("a scenario of the list has settings") };
        assert!(settings.replications >= 1 && settings.currency.len() == 3);
        assert!(settings.duration.is_none_or(|span| span.value > 0.0 && span.fault().is_none()));
        let unread = simulation.unread(&head.id);
        assert!(unread.iter().all(|unread| !unread.parameter.is_empty() && !unread.why.to_string().is_empty()));
        assert!(simulation.kept(&head.id).len() <= 4);
        for element in simulation.elements_of(&head.id).take(8).chain(ELEMENTS) {
            for name in Name::ALL {
                if let Some(found) = simulation.value(&head.id, element, name) {
                    // A cost for a time unit may pass its bound when it is that of another scenario for a longer unit.
                    assert!(found.value.name() == name && (name == Name::UnitCost || found.value.fault().is_none()), "{found:?}");
                }
            }
        }
        let needed = simulation.needs(&head.id, (0, 2), &[1]);
        assert!(needed.needs.of.len() <= 32 && needed.needs.of.iter().all(|need| need.quantity > 0));
        assert!(needed.needs.how == How::All || needed.needs.of.len() > 1);
    }
}

/// Makes one edit that the bytes choose. → whether it says that something changed.
fn edit(simulation: &mut Simulation, choices: &mut Choices<'_>) -> bool {
    let scenario = *choices.of(&SCENARIOS);
    let element = *choices.of(&ELEMENTS);
    match choices.below(9) {
        0..=2 => set(simulation, scenario, element, &value(choices)),
        3 => clear(simulation, scenario, element, *choices.of(&Name::ALL)),
        4 => set_needs(simulation, scenario, choices),
        5 => {
            let changes = changes(choices);
            losing_nothing(simulation, &TIMES_OF_A_SCENARIO, |simulation| simulation.set_settings(scenario, &changes).unwrap_or(false))
        }
        6 => {
            let copy = (choices.below(2) == 0).then_some(scenario);
            losing_nothing(simulation, &[], |simulation| simulation.add_scenario(None, copy).is_ok())
        }
        7 => simulation.delete_scenario(scenario).unwrap_or(false),
        _ => {
            let kind = choices.below(4);
            let fate = |name: &str| match kind {
                _ if name != element => Fate::Keep,
                0 => Fate::Drop,
                1 => Fate::To(vec!["p9.s9".into()]),
                2 => Fate::Also(vec!["p9.s1".into(), "p9.s2".into()]),
                _ => Fate::Keep,
            };
            let gone = choices.below(2) == 0;
            simulation.rewrite(fate, |name| (!gone || name != "r1").then(|| name.to_owned())).unwrap_or(false)
        }
    }
}

/// Sets a value, which is then read, and no other value of the element is another.
fn set(simulation: &mut Simulation, scenario: &str, element: &str, value: &Value) -> bool {
    let others = |simulation: &Simulation| Name::ALL.map(|name| (name != value.name()).then(|| simulation.value(scenario, element, name)));
    let (before, kept) = (others(simulation), strange(simulation, taken(value.name())));
    let Ok(changed) = simulation.set(scenario, element, value) else { return false };
    let Some(found) = simulation.value(scenario, element, value.name()) else { panic!("{value:?} was set and is not there") };
    assert!(found.value == *value && found.from == diacraft_bpsim::Origin::Own, "{value:?} was set and {found:?} is read");
    assert_eq!((others(simulation), strange(simulation, taken(value.name()))), (before, kept), "what is not set stays");
    changed
}

/// Clears a value. The scenario has none of its own then.
fn clear(simulation: &mut Simulation, scenario: &str, element: &str, name: Name) -> bool {
    let kept = strange(simulation, taken(name));
    let Ok(changed) = simulation.clear(scenario, element, name) else { return false };
    assert!(simulation.value(scenario, element, name).is_none_or(|found| found.from == diacraft_bpsim::Origin::Inherited));
    assert_eq!(strange(simulation, taken(name)), kept, "what no one knows stays");
    changed
}

fn set_needs(simulation: &mut Simulation, scenario: &str, choices: &mut Choices<'_>) -> bool {
    let how = if choices.below(2) == 0 { How::All } else { How::Any };
    let count = choices.below(4);
    let of = (1..=3).take(count).map(|resource| Need { resource, quantity: 1 + u32::from(choices.below(2) == 0) }).collect();
    let needs = Needs { how: if count > 1 { how } else { How::All }, of };
    let kept = strange(simulation, taken(Name::Needs));
    let Ok(changed) = simulation.set_needs(scenario, (0, 2), Some(&needs), &[1]) else { return false };
    let found = simulation.needs(scenario, (0, 2), &[1]);
    assert!(found.unread.is_none() && found.needs == needs, "{needs:?} was set and {found:?} is read");
    assert_eq!(strange(simulation, taken(Name::Needs)), kept, "what no one knows stays");
    changed
}

/// The parameters whose normal values an edit of `name` takes out or replaces. A quantity takes the word on whether the resource is there with it.
fn taken(name: Name) -> &'static [&'static str] {
    match name {
        Name::Arrivals => &["TriggerCount"],
        Name::Probability => &["Probability"],
        Name::Interval => &["InterTriggerTimer"],
        Name::Time => &["ProcessingTime"],
        Name::Cost => &["FixedCost"],
        Name::Needs => &["Selection"],
        Name::Quantity => &["Quantity", "Availability"],
        Name::UnitCost => &["UnitCost"],
    }
}

/// The comments and the elements that no edit of a value writes, in their order. What stands in a normal value of one of the parameters `taken` goes with that value. An element is
/// BPSim's by what its prefix stands for where it is, so that data in the default namespace is told from another program's.
fn strange(simulation: &Simulation, taken: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let nothing = Rc::new(BTreeMap::new());
    let nodes = simulation.clone().into_nodes();
    let mut open: Vec<(String, Rc<Bound>, RawNode)> = nodes.into_iter().map(|node| (String::new(), Rc::clone(&nothing), node)).collect();
    while let Some((parent, mut bound, node)) = open.pop() {
        match node {
            RawNode::Element(el) => {
                declare(&mut bound, &el);
                let (prefix, local) = el.name.split_once(':').unwrap_or(("", &el.name));
                if taken.contains(&parent.as_str()) && KINDS.contains(&local) && el.attrs.get("validFor").is_none() {
                    continue;
                }
                if bound.get(prefix).is_none_or(|space| space != BPSIM_URN) || HELD.contains(&local) {
                    found.push(el.name.to_string());
                }
                let local = local.to_owned();
                open.extend(el.children.into_iter().map(|child| (local.clone(), Rc::clone(&bound), child)));
            }
            RawNode::Comment(text) => found.push(text.to_string()),
            _ => {}
        }
    }
    found
}

/// Adds the namespaces that `el` declares to `bound`.
fn declare(bound: &mut Rc<Bound>, el: &RawElement) {
    for (name, uri) in el.attrs.iter() {
        let prefix = if name == "xmlns" { Some("") } else { name.strip_prefix("xmlns:") };
        if let Some(prefix) = prefix {
            Rc::make_mut(bound).insert(prefix.to_owned(), uri.to_owned());
        }
    }
}

/// How often each of `found` stands in it.
fn counted(found: Vec<String>) -> BTreeMap<String, usize> {
    found.into_iter().fold(BTreeMap::new(), |mut counts, one| {
        *counts.entry(one).or_insert(0) += 1;
        counts
    })
}

/// Makes an edit that may add to what no one knows, and holds it to take nothing of that away. → what the edit gives.
fn losing_nothing(simulation: &mut Simulation, taken: &[&str], edit: impl FnOnce(&mut Simulation) -> bool) -> bool {
    let kept = counted(strange(simulation, taken));
    let changed = edit(simulation);
    let now = counted(strange(simulation, taken));
    assert!(kept.iter().all(|(one, count)| now.get(one).is_some_and(|now| now >= count)), "what is not set stays");
    changed
}

fn value(choices: &mut Choices<'_>) -> Value {
    let unit = *choices.of(&[TimeUnit::Second, TimeUnit::Minute, TimeUnit::Hour, TimeUnit::Day]);
    let number = *choices.of(&[0.0, 1.0, 0.1, 2.5, 1e-9, 1.0 / 3.0]);
    let draws = [
        Distribution::Constant(number),
        Distribution::Uniform { min: 0.0, max: number },
        Distribution::Erlang { mean: number + 1.0, k: 3 },
        Distribution::Points { points: vec![diacraft_sim::Point { share: 1.0, value: number }], between: number > 0.5 },
    ];
    let timing = Timing { draw: choices.of(&draws).clone(), unit };
    let count = *choices.of(&[0, 1, 1_000_000]);
    choices
        .of(&[
            Value::Arrivals(count),
            Value::Probability(number.min(1.0)),
            Value::Interval(timing.clone()),
            Value::Time(timing),
            Value::Cost(number),
            Value::Quantity(count),
            Value::UnitCost(number),
        ])
        .clone()
}

fn changes(choices: &mut Choices<'_>) -> Changes {
    let span = Span { value: *choices.of(&[1.0, 2.5]), unit: TimeUnit::Hour };
    let all = [
        Changes { time_unit: Some(TimeUnit::Day), ..Changes::default() },
        Changes { time_unit: Some(TimeUnit::Second), ..Changes::default() },
        Changes { name: Some("New".into()), level: Some(Level::Resources), ..Changes::default() },
        Changes { duration: Some(Some(span)), warm_up: Some(None), ..Changes::default() },
        Changes { duration: Some(None), warm_up: Some(Some(span)), seed: Some(-4), ..Changes::default() },
        Changes { currency: Some("SEK".into()), replications: Some(3), description: Some(String::new()), ..Changes::default() },
    ];
    choices.of(&all).clone()
}
