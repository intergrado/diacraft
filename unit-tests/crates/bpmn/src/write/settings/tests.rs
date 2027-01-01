use std::sync::Arc;

use diacraft_container::xml::parse;

use super::*;
use crate::limits::{KEEP_LIMITS, MAX_DECLARATIONS, MAX_FILE_BYTES};
use crate::model::Of;
use crate::write::contents::Contents;
use crate::write::model::{Node as Step, Scope, Settings};
use crate::write::tests::make::{data_flow, key, nodes, object, one_process, task, text};
use crate::write::{write_with, written_by};

/// 15 bytes and two items in the file, and 22 bytes for the declaration on the root.
const SMALL: &str = r#"<acme:x xmlns:acme="urn:acme" k="1"/>"#;

/// What stands on the root besides, before `written` asks.
#[derive(Clone, Copy, Default)]
struct Besides {
    declarations: usize,
    bytes: usize,
}

fn part(of: Of, attributes: &[(&str, &str)], content: &[&str]) -> Part {
    let attributes = attributes.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect();
    Part { attributes, content: content.iter().map(|text| Node::El(parse(text.as_bytes()).unwrap())).collect(), ..Part::new(of) }
}

fn held(part: Part) -> Arc<Settings> {
    Arc::new(Settings { parts: vec![part], ..Settings::default() })
}

/// A file of a task for each of `settings`, with the IDs from 1 on.
fn tasks(settings: Vec<Arc<Settings>>) -> File {
    let steps = (1..).zip(settings).map(|(shape, settings)| {
        let mut step = task(shape, "");
        step.common.settings = settings;
        step
    });
    nodes(steps.collect())
}

/// The text of `file` when its settings have `limits`, and what is told of them.
fn written(file: &File, limits: &KeepLimits, besides: Besides) -> (String, Kept) {
    let (text, kept, _) = planned(file, limits, besides);
    (text, kept)
}

/// [`written`], with what is told of the technical details.
fn planned(file: &File, limits: &KeepLimits, besides: Besides) -> (String, Kept, Details) {
    let (contents, ids) = (Contents::of(file), Ids::of(file));
    let holders = Holders::of(file, &contents);
    let (without, visits) = written_by(file, &ids, None, &Room::default(), Some(Vec::new())).unwrap();
    let bytes = without.bytes.len() + besides.bytes;
    let asked = Asked { file, contents: &contents, ids: &ids, holders: &holders, visits: &visits, declarations: besides.declarations, bytes };
    let (room, kept, details) = plan(&asked, limits);
    (String::from_utf8(write_with(file, &ids, None, &room).unwrap().bytes).unwrap(), kept, details)
}

fn count(text: &str, of: &str) -> usize {
    text.matches(of).count()
}

/// The writer takes of a setting what the reader takes of an element, so that what is written is read again.
#[test]
fn a_setting_is_written_with_as_many_declarations_as_the_reader_takes() {
    // The setting declares its own prefix and `count - 1` more, and the root declares the prefix of its name, which the setting then does not.
    let declaring = |count: usize| {
        let more: String = (1..count).map(|at| format!(" xmlns:n{at}=\"urn:{at}\"")).collect();
        let setting = format!(r#"<acme:x xmlns:acme="urn:acme"{more} k="1"/>"#);
        tasks(vec![held(part(Of::Element, &[], &[&setting]))])
    };
    let (text, kept) = written(&declaring(257), &KEEP_LIMITS, Besides::default());
    assert_eq!((count(&text, "<acme:x "), kept.left_out), (1, Vec::new()));
    crate::read(text.as_bytes(), 1 << 30).map(drop).unwrap();
    assert_eq!(written(&declaring(258), &KEEP_LIMITS, Besides::default()).1.left_out, [key(1)]);
}

#[test]
fn the_first_setting_that_does_not_fit_ends_it() {
    let small = || held(part(Of::Element, &[], &[SMALL]));
    let file = tasks(vec![small(), small(), small()]);
    let within = |limits: KeepLimits| {
        let (text, kept) = written(&file, &limits, Besides::default());
        assert_eq!(count(&text, "xmlns:acme="), usize::from(text.contains("<acme:x ")));
        assert_eq!(kept.namespaces.len(), usize::from(text.contains("<acme:x ")));
        (count(&text, r#"<acme:x k="1"/>"#), kept.left_out)
    };
    // The declaration is counted with the setting that brings it.
    for (most, settings) in [(36, 0), (37, 1), (51, 1), (52, 2), (66, 2), (67, 3)] {
        let left_out: Vec<Key> = (settings + 1..=3).map(key).collect();
        assert_eq!(within(KeepLimits { written: most, ..KEEP_LIMITS }), (usize::try_from(settings).unwrap(), left_out), "{most} bytes");
    }
    assert_eq!(within(KeepLimits { items: 5, ..KEEP_LIMITS }), (2, vec![key(3)]));
    // Its two names and its value have 8 bytes.
    assert_eq!(within(KeepLimits { bytes: 15, ..KEEP_LIMITS }), (1, vec![key(2), key(3)]));

    // A small one after a large one is left out too, but one past the limits of a single setting is left out alone.
    let large = held(part(Of::Element, &[], &[r#"<acme:y xmlns:acme="urn:acme" k="0123456789"/>"#]));
    let file = tasks(vec![small(), large, small()]);
    let (text, kept) = written(&file, &KeepLimits { written: 60, ..KEEP_LIMITS }, Besides::default());
    assert_eq!((count(&text, "<acme:"), kept.left_out), (1, vec![key(2), key(3)]));
    let (text, kept) = written(&file, &KeepLimits { bytes_each: 10, ..KEEP_LIMITS }, Besides::default());
    assert_eq!((count(&text, "<acme:"), kept.left_out), (2, vec![key(2)]));
}

#[test]
fn settings_take_the_room_that_the_file_leaves_them() {
    let file = tasks(vec![held(part(Of::Element, &[("xmlns:acme", "urn:acme"), ("acme:k", "1")], &[SMALL]))]);
    let full = Besides { bytes: MAX_FILE_BYTES - 5_000, ..Besides::default() };
    assert!(written(&file, &KEEP_LIMITS, full).0.contains("<acme:x "));
    let (text, kept) = written(&file, &KEEP_LIMITS, Besides { bytes: MAX_FILE_BYTES - written(&file, &KEEP_LIMITS, full).0.len(), ..full });
    assert!(!text.contains("<acme:x "));
    assert_eq!(kept.left_out, [key(1)]);
    // The reader takes 65,536 declarations, and those of the root are counted whether they stand there or not.
    let own = tasks(vec![held(part(Of::Element, &[], &[r#"<x xmlns="urn:x"/>"#]))]);
    let most = MAX_DECLARATIONS - MAX_DECLARATIONS_EACH;
    assert!(written(&own, &KEEP_LIMITS, Besides { declarations: most - 1, bytes: 0 }).0.contains("<x xmlns="));
    assert_eq!(written(&own, &KEEP_LIMITS, Besides { declarations: most, bytes: 0 }).1.left_out, [key(1)]);
}

#[test]
fn settings_and_technical_details_share_the_limits() {
    let both = |quantity: &str| {
        let details = parse(format!(r#"<details completionQuantity="{quantity}"/>"#).as_bytes()).unwrap();
        held(Part { details: Some(details), ..part(Of::Element, &[], &[SMALL]) })
    };
    let file = tasks(vec![both("2"), both("3")]);
    // Each detail has 19 bytes and each setting 8, and what is of one task stands together, the detail first.
    for (most, settings, details) in [(54, 2, 2), (53, 1, 2), (45, 1, 1), (26, 0, 1), (18, 0, 0)] {
        let (text, kept, told) = planned(&file, &KeepLimits { bytes: most, ..KEEP_LIMITS }, Besides::default());
        assert_eq!((count(&text, "<acme:x "), count(&text, "completionQuantity=")), (settings, details), "{most} bytes");
        let without = |there: usize| (1..).map(key).take(2).skip(there).collect::<Vec<Key>>();
        assert_eq!((kept.left_out, told.left_out), (without(settings), without(details)), "{most} bytes");
        assert_eq!(told.written, u64::try_from(details).unwrap());
    }
}

#[test]
fn what_thousands_of_shapes_hold_is_looked_into_once() {
    let shared = held(part(Of::Element, &[("acme:k", "1")], &["<bpmn:task/>"]));
    let file = tasks(vec![shared; 5_000]);
    let holders = Holders::of(&file, &Contents::of(&file));
    assert_eq!((holders.parts().count(), Allowed::of_all(&holders, &KEEP_LIMITS).len()), (5_000, 1));
    let (text, kept) = written(&file, &KEEP_LIMITS, Besides::default());
    assert_eq!((kept.left_out.len(), kept.namespaces.len()), (5_000, 0));
    assert!(!text.contains("acme"));
}

#[test]
fn settings_that_are_left_out_one_after_the_other_end_it_too() {
    let limits = KeepLimits { items: 10, bytes: 1_000, ..KEEP_LIMITS };
    // The writer's own prefixes for other namespaces: seven of the eight get another.
    let own = ["bpmn", "bpmndi", "dc", "di", "color", "diacraft", "xsi", "bpsim"];
    let declared: Vec<(String, String)> = own.iter().map(|prefix| (format!("xmlns:{prefix}"), format!("urn:{prefix}"))).collect();
    let with = |prefixes: &[&str]| {
        let attributes = prefixes.iter().map(|prefix| (format!("{prefix}:k"), "1".to_owned()));
        held(Part { attributes: declared.iter().cloned().chain(attributes).collect(), content: Vec::new(), ..Part::new(Of::Element) })
    };
    for (more, is_last_there) in [(50, true), (200, false)] {
        let mut settings = vec![with(&own)];
        settings.extend(vec![with(&["bpsim"]); more]);
        settings.push(held(part(Of::Element, &[], &[SMALL])));
        let last = u32::try_from(settings.len()).unwrap();
        let (text, kept) = written(&tasks(settings), &limits, Besides::default());
        assert!(text.contains(" ns1:k=\"1\" ns2:k=\"1\" ns3:k=\"1\" ns4:k=\"1\" ns5:k=\"1\" ns6:k=\"1\" ns7:k=\"1\""), "{text}");
        assert_eq!(text.contains("<acme:x "), is_last_there, "after {more}");
        assert_eq!(kept.left_out.contains(&key(last)), !is_last_there);
        assert_eq!(kept.left_out.len(), more + 1 + usize::from(!is_last_there));
    }
}

#[test]
fn a_part_past_the_limits_is_the_same_as_no_other() {
    let deep = r#"<a:x xmlns:a="urn:a"><a:x><a:x/></a:x></a:x>"#;
    let told = |depth: usize| {
        let mut data = [object(1, "", "o"), object(2, "", "o"), object(3, "", "o")];
        for data in &mut data {
            data.common.settings = held(part(Of::Behind, &[], &[deep]));
        }
        let file = one_process(Scope { data: data.to_vec(), ..Scope::default() });
        written(&file, &KeepLimits { depth, ..KEEP_LIMITS }, Besides::default()).1.left_out
    };
    assert!(told(3).is_empty());
    // The first has nothing that may stand in the file, and nobody walks through the others to compare them.
    assert_eq!(told(2), [1, 2, 3].map(key));
}

#[test]
fn every_declaration_in_an_element_is_counted() {
    let el = parse(br#"<x xmlns="urn:x" a="1"><y xmlns:a="urn:a" xmlns:b="urn:b"/><y><z xmlns=""/></y></x>"#).unwrap();
    assert_eq!(declarations_in(&el), 4);
}

/// The step with the ID `shape`, which has ten inputs. Three lines bring data into three of them, and associations without a line into the rest.
fn step_with_data(shape: u32) -> Step {
    let details = |text: &str| held(Part { details: Some(parse(text.as_bytes()).unwrap()), ..Part::new(Of::Element) });
    let ends = |input: u32| format!("<bpmn:sourceRef>D</bpmn:sourceRef><bpmn:targetRef>In{shape}_{input}</bpmn:targetRef>");
    let of_each = |inputs: std::ops::Range<u32>, says: &dyn Fn(u32) -> String| inputs.map(says).collect::<String>();
    let inputs = of_each(0..10, &|input| format!(r#"<bpmn:dataInput id="In{shape}_{input}" name="x"/>"#));
    let names = of_each(0..10, &|input| format!("<bpmn:dataInputRefs>In{shape}_{input}</bpmn:dataInputRefs>"));
    let undrawn = of_each(3..10, &|input| format!("<bpmn:dataInputAssociation>{}</bpmn:dataInputAssociation>", ends(input)));
    let mut step = task(shape, "");
    step.common.settings = details(&format!(
        "<details><bpmn:ioSpecification>{inputs}<bpmn:inputSet>{names}</bpmn:inputSet><bpmn:outputSet/></bpmn:ioSpecification>{undrawn}</details>"
    ));
    for input in 0..3 {
        let mut line = data_flow(10_000 + shape * 3 + input, 1, false);
        line.common.settings = details(&format!("<details>{}<bpmn:transformation>x</bpmn:transformation></details>", ends(input)));
        step.inputs.push(line);
    }
    step
}

/// How many steps the references take in a file of `count` steps with ten data associations each.
fn steps_for_data(count: u32) -> u64 {
    let steps = (2..count + 2).map(step_with_data).collect();
    let mut file = one_process(Scope { nodes: steps, data: vec![object(1, "Order", "")], ..Scope::default() });
    file.kept = vec![(key(1), text("D"))];
    let (contents, ids) = (Contents::of(&file), Ids::of(&file));
    let holders = Holders::of(&file, &contents);
    let (_, visits) = written_by(&file, &ids, None, &Room::default(), Some(Vec::new())).unwrap();
    let allowed = Allowed::of_all(&holders, &KEEP_LIMITS);
    let (places, left_out) = holders.places(&visits, &allowed);
    let asked =
        details::Asked { file: &file, contents: &contents, ids: &ids, holders: &holders, visits: &visits, places: &places, limits: &KEEP_LIMITS };
    let fittings = details::Fittings::of(&asked);
    let plan = details::Plan::of(asked, &fittings, left_out.details);
    let (steps, unwritten) = (plan.steps(), plan.ports().unwritten.len());
    assert_eq!(unwritten, 3 * usize::try_from(count).unwrap(), "each line ends on an input of its step");
    assert_eq!(plan.finish().left_out, []);
    steps
}

#[test]
fn twice_the_data_associations_take_twice_the_work() {
    let (few, many) = (steps_for_data(500), steps_for_data(1_000));
    assert!(many * 10 <= few * 22, "{few} and {many} steps");
}
