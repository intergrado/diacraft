//! Walks of commands from fixed seeds over a drawing with another program's settings, two resources and technical details: whatever a person does, each
//! shape that is left has the settings of the element it shows, each row that is left names an entry, and a save has the entries that are named and no other. Its BPMN file is a valid one, whose
//! every closed reference names an element, and Undo to the start gives the first file.

mod closed;

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{RawElement, RawNode, RowKey, SectionKey, Sheet};
use diacraft_engine::Session;
use diacraft_testkit_base::rng::SplitMix;
use serde_json::{Value as Json, json};

use super::kept::element_id;
use super::{drawing_of, exported, settings_classes};
use crate::check_session;
use crate::draw::shapes::edit::doc;
use crate::io::formats::bpmnfile::details::noted;
use crate::io::formats::bpmnfile::settings::opening::FILE;
use crate::io::formats::bpmnfile::settings::{NAMES, SECRET, element, key, keys, rows};
use crate::run;
use crate::support::native_common::{Dir, opened};
use closed::led_nowhere;

/// The tests take 4 walks each, so that they run beside each other.
macro_rules! walks {
    ($($name:ident $test:literal)*) => {
        $(
            #[test]
            fn $name() {
                walks($test);
            }
        )*
    };
}

walks! {
    walks_with_settings_0_to_3 0
    walks_with_settings_4_to_7 1
    walks_with_settings_8_to_11 2
    walks_with_settings_12_to_15 3
    walks_with_settings_16_to_19 4
    walks_with_settings_20_to_23 5
    walks_with_settings_24_to_27 6
    walks_with_settings_28_to_31 7
    walks_with_settings_32_to_35 8
    walks_with_settings_36_to_39 9
    walks_with_settings_40_to_43 10
    walks_with_settings_44_to_47 11
    walks_with_settings_48_to_51 12
    walks_with_settings_52_to_55 13
    walks_with_settings_56_to_59 14
    walks_with_settings_60_to_63 15
    walks_with_settings_64_to_67 16
    walks_with_settings_68_to_71 17
    walks_with_settings_72_to_75 18
    walks_with_settings_76_to_79 19
    walks_with_settings_80_to_83 20
    walks_with_settings_84_to_87 21
    walks_with_settings_88_to_91 22
    walks_with_settings_92_to_95 23
    walks_with_settings_96_to_99 24
    walks_with_settings_100_to_103 25
    walks_with_settings_104_to_107 26
    walks_with_settings_108_to_111 27
    walks_with_settings_112_to_115 28
    walks_with_settings_116_to_119 29
    walks_with_settings_120_to_123 30
    walks_with_settings_124_to_127 31
    walks_with_settings_128_to_131 32
    walks_with_settings_132_to_135 33
    walks_with_settings_136_to_139 34
    walks_with_settings_140_to_143 35
    walks_with_settings_144_to_147 36
    walks_with_settings_148_to_151 37
    walks_with_settings_152_to_155 38
    walks_with_settings_156_to_159 39
    walks_with_settings_160_to_163 40
    walks_with_settings_164_to_167 41
    walks_with_settings_168_to_171 42
    walks_with_settings_172_to_175 43
    walks_with_settings_176_to_179 44
    walks_with_settings_180_to_183 45
    walks_with_settings_184_to_187 46
    walks_with_settings_188_to_191 47
    walks_with_settings_192_to_195 48
    walks_with_settings_196_to_199 49
}

/// How many steps a walk has, and how many walks one test takes. nextest ends a test at two minutes.
const STEPS: usize = 32;
const WALKS: u64 = 4;

/// The words with which the writer of `.odg` refuses a change that it cannot write.
const NOT_YET: &str = "this file is written in a way that DiaCraft cannot add the change to";

/// Most pages and most shapes of a page, so that no walk grows without end.
const MOST_PAGES: usize = 4;
const MOST_SHAPES: usize = 24;

/// What the file of the walks has beside that, each with what it stands in the place of: two resources, each with settings of its own, an end behind the task, and details of the
/// process, of the steps and of a condition. Those lead to a message and a data type at the root.
const MORE: [(&str, &str); 5] = [
    (
        r#"<bpmn:process id="Proc""#,
        concat!(
            r#"<bpmn:itemDefinition id="Item" structureRef="Order"/><bpmn:message id="Msg" name="Paid" itemRef="Item"/>"#,
            r#"<bpmn:resource id="R1" name="Clerk" acme:team="desk"/><bpmn:resource id="R2" name="Judge">"#,
            r#"<bpmn:extensionElements><acme:rank of="s3cret"/></bpmn:extensionElements></bpmn:resource><bpmn:process id="Proc" isExecutable="true""#
        ),
    ),
    (r#"<bpmn:startEvent id="S"/>"#, r#"<bpmn:startEvent id="S"><bpmn:messageEventDefinition messageRef="Msg"/></bpmn:startEvent>"#),
    (r#"id="T" name="Pay""#, r#"id="T" name="Pay" implementation="urn:example:pay" startQuantity="2""#),
    (
        "  </bpmn:process>",
        concat!(
            r#"<bpmn:endEvent id="E"/><bpmn:sequenceFlow id="F2" sourceRef="T" targetRef="E"><bpmn:conditionExpression "#,
            r#"xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:type="bpmn:tFormalExpression" evaluatesToTypeRef="Item">x &gt; 1</bpmn:conditionExpression>"#,
            "</bpmn:sequenceFlow></bpmn:process>"
        ),
    ),
    (
        "</bpmndi:BPMNPlane>",
        concat!(
            r#"<bpmndi:BPMNShape id="E_1" bpmnElement="E"><dc:Bounds x="400" y="100" width="36" height="36"/></bpmndi:BPMNShape>"#,
            r#"<bpmndi:BPMNEdge id="F2_1" bpmnElement="F2"><di:waypoint x="300" y="118"/><di:waypoint x="400" y="118"/></bpmndi:BPMNEdge></bpmndi:BPMNPlane>"#
        ),
    ),
];

/// The rows that say what a step or a flow is, each with what a person may make of it. Another trigger, another task and a flow made the default take a detail its place, or give it back.
const KINDS: [(&str, &[&str]); 4] = [
    ("BpmnTriggerOrResult", &["None", "Message", "Timer", "Error", "Signal", "Conditional"]),
    ("BpmnTaskType", &["None", "Service", "User", "Send", "Receive", "Script"]),
    ("BpmnLoopType", &["None", "Standard", "Parallel MultiInstance", "Sequential MultiInstance"]),
    ("BpmnConditionType", &["None", "Default", "Expression"]),
];

/// What Change Shape makes of a shape.
const MASTERS: [&str; 6] = ["bpmn.task", "bpmn.sub-process", "bpmn.gateway", "bpmn.end-event", "bpmn.data-object", "rectangle"];

struct Walk {
    s: Session,
    dir: Dir,
    random: SplitMix,
    /// The element of the entries, as the opening made it. No command of a walk brings a setting that the drawing lacks.
    entries: RawElement,
    /// The format that the drawing was last saved in.
    format: &'static str,
    /// Whether the drawing became what a file reads as, which it does when it stands in an `.odg` and is saved as a `.vsdx`. That has no entry that nothing names. Undo brings back the drawing from
    /// before with all of them.
    is_read_again: bool,
    /// The key of each element of the file that has settings, by its id.
    of_elements: BTreeMap<String, String>,
    /// The keys of the drawing and of its page.
    of_drawing: String,
    of_page: String,
    /// The BPMN file of the opened drawing.
    first: String,
    /// What was done, for the words of a failure.
    done: Vec<String>,
}

/// A shape of a page: its number, and whether it has members.
#[derive(Clone, Copy)]
struct Top {
    id: u32,
    is_group: bool,
}

impl Walk {
    fn new(seed: u64) -> Walk {
        let mut s = drawing_of(&file());
        let (first, _) = exported(&mut s);
        let named: BTreeMap<String, String> = rows(doc(&s)).into_iter().collect();
        assert_eq!(named.len(), 8, "the drawing, its page, the two resources, the start, the task and the flows: {named:?}");
        let entries = element(doc(&s)).unwrap().clone();
        let mut walk = Walk {
            s,
            dir: Dir::new(),
            random: SplitMix(seed),
            entries,
            format: "",
            is_read_again: false,
            of_elements: BTreeMap::new(),
            of_drawing: named["d"].clone(),
            of_page: named["p1"].clone(),
            first,
            done: Vec::new(),
        };
        walk.of_elements = walk.shown().into_iter().filter_map(|(_, _, element, key)| Some((element?, key?))).collect();
        assert_eq!(walk.of_elements.keys().collect::<Vec<_>>(), ["F", "F2", "S", "T"]);
        walk
    }

    fn one<T: Copy>(&mut self, of: &[T]) -> Option<T> {
        of.get(self.random.below(of.len())).copied()
    }

    /// Runs a command that may refuse.
    fn execute(&mut self, command: &str, params: Json) {
        self.tried(command, params).ok();
    }

    /// Runs a command. → the words of its refusal, when it refuses.
    fn tried(&mut self, command: &str, params: Json) -> Result<(), String> {
        let answer = self.s.execute(command, &params);
        self.done.push(format!("{command} {params}{}", if answer.is_ok() { "" } else { ", refused" }));
        answer.map(|_| ()).map_err(|refusal| refusal.to_string())
    }

    fn pages(&self) -> Vec<u32> {
        doc(&self.s).pages.iter().map(|page| page.id).collect()
    }

    /// The shapes that stand on `page` itself.
    fn tops(&self, page: u32) -> Vec<Top> {
        let shapes = doc(&self.s).page(page).unwrap().shapes.iter();
        shapes.map(|shape| Top { id: shape.id, is_group: shape.children.iter().next().is_some() }).collect()
    }

    /// Every shape, with its page, the id of the element that it shows and the key that it has.
    fn shown(&self) -> Vec<(u32, u32, Option<String>, Option<String>)> {
        let doc = doc(&self.s);
        let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk().map(|(shape, _)| (page.id, shape)));
        let element = |sheet| element_id(sheet).filter(|id| !id.is_empty());
        shapes.map(|(page, shape)| (page, shape.id, element(&shape.sheet), key(doc, page, shape.id))).collect()
    }

    /// Whether a page has an element of BPMN yet. A rectangle that was one keeps its row of the id, and a flow that joins two of those is none.
    fn has_elements(&mut self) -> bool {
        let pages = self.pages();
        pages.into_iter().any(|page| run(&mut self.s, "bpmn.graph", json!({"page": page}))["elements"].as_array().is_some_and(|all| !all.is_empty()))
    }

    /// Does one thing. → what is wrong with it.
    fn step(&mut self) -> Vec<String> {
        let page = self.one(&self.pages()).unwrap();
        let tops = self.tops(page);
        let (one, other) = (self.one(&tops), self.one(&tops));
        let ids: Vec<u32> = one.iter().chain(&other).map(|top| top.id).collect::<BTreeSet<_>>().into_iter().collect();
        match self.random.below(24) {
            0 | 1 if tops.len() < MOST_SHAPES => self.execute("shape.duplicate", json!({"page": page, "ids": ids})),
            2 => self.execute("shape.group", json!({"page": page, "ids": ids})),
            3 => {
                let groups: Vec<u32> = tops.iter().filter(|top| top.is_group).map(|top| top.id).collect();
                if let Some(group) = self.one(&groups) {
                    self.execute("shape.ungroup", json!({"page": page, "ids": [group]}));
                }
            }
            4 | 5 => self.execute("shape.delete", json!({"page": page, "ids": ids})),
            6..=8 => self.execute("edit.undo", json!({})),
            9 => self.execute("edit.redo", json!({})),
            10 if self.pages().len() < MOST_PAGES => self.execute("page.duplicate", json!({"id": page})),
            10 => self.execute("page.delete", json!({"id": page})),
            11 => {
                let master = self.one(&MASTERS).unwrap();
                self.execute("shape.change", json!({"page": page, "ids": ids, "master": master}));
            }
            12 => {
                let command = self.one(&["edit.cut", "edit.copy"]).unwrap();
                self.execute(command, json!({"page": page, "ids": ids}));
            }
            13 if tops.len() < MOST_SHAPES => self.execute("edit.paste", json!({"page": page})),
            14 => return self.change_a_resource(),
            15..=18 => self.make_another_kind(page),
            19 if tops.len() < MOST_SHAPES => self.execute("shape.drop", json!({"master": "bpmn.pool", "page": page, "x": 5, "y": 4})),
            19 | 20 => self.fill_a_pool(page, &ids),
            21 => self.empty_a_pool(page),
            _ => return self.save(),
        }
        self.faults()
    }

    /// Makes another kind of a shape of `page`, or of a flow.
    fn make_another_kind(&mut self, page: u32) {
        let (row, words) = self.one(&KINDS).unwrap();
        let shapes = doc(&self.s).page(page).unwrap().shapes.iter();
        let having: Vec<u32> = shapes.filter(|shape| has_row(&shape.sheet, row)).map(|shape| shape.id).collect();
        if let (Some(id), Some(word)) = (self.one(&having), self.one(words)) {
            self.execute("shapedata.set", json!({"page": page, "id": id, "row": row, "value": word}));
        }
    }

    /// A lane of a pool of `page`.
    fn lane(&mut self, page: u32) -> Option<u32> {
        let told = self.s.execute("swimlane.info", &json!({"page": page})).ok()?;
        let structures = told["structures"].as_array()?.iter();
        let lanes: Vec<u64> =
            structures.filter_map(|structure| structure["lanes"].as_array()).flatten().filter_map(|lane| lane["id"].as_u64()).collect();
        u32::try_from(self.one(&lanes)?).ok()
    }

    fn fill_a_pool(&mut self, page: u32, ids: &[u32]) {
        if let Some(lane) = self.lane(page) {
            self.execute("container.add_member", json!({"page": page, "ids": ids, "container": lane}));
        }
    }

    /// Deletes everything that stands in a lane of `page`. The pool stays.
    fn empty_a_pool(&mut self, page: u32) {
        let Some(lane) = self.lane(page) else { return };
        let told = self.s.execute("container.info", &json!({"page": page, "ids": [lane]}));
        let members: Vec<Json> = told.ok().and_then(|told| told["containers"][0]["members"].as_array().cloned()).unwrap_or_default();
        if !members.is_empty() {
            self.execute("shape.delete", json!({"page": page, "ids": members}));
        }
    }

    /// Adds, renames or deletes a resource. The others keep what they have, and a new one has nothing.
    fn change_a_resource(&mut self) -> Vec<String> {
        let of_resources = |walk: &Walk| rows(doc(&walk.s)).into_iter().filter(|(holder, _)| holder.starts_with('r')).collect::<Vec<_>>();
        let before = of_resources(self);
        let number = 1 + self.random.below(3);
        let kept = match self.random.below(3) {
            0 => {
                self.execute("bpmn.resource_add", json!({"name": format!("Clerk {}", self.done.len())}));
                before
            }
            1 => {
                self.execute("bpmn.resource_set", json!({"resource": number, "name": format!("Judge {}", self.done.len())}));
                before
            }
            _ => {
                self.execute("bpmn.resource_delete", json!({"resource": number, "clear": true}));
                before.into_iter().filter(|(holder, _)| *holder != format!("r{number}")).collect()
            }
        };
        let mut found = self.faults();
        let after = of_resources(self);
        if after != kept {
            found.push(format!("the rows of the resources are {after:?} and not {kept:?}"));
        }
        found
    }

    /// What of the open drawing is not as the rules say.
    fn faults(&self) -> Vec<String> {
        let mut found: Vec<String> = check_session(&self.s).err().into_iter().collect();
        let doc = doc(&self.s);
        let (held, first) = (element(doc), &self.entries);
        if held != Some(first) {
            let lost = if self.is_read_again {
                0
            } else {
                elements(first).filter(|entry| !held.is_some_and(|held| elements(held).any(|one| one == *entry))).count()
            };
            let others: Vec<&RawElement> = held.into_iter().flat_map(elements).filter(|entry| !elements(first).any(|one| one == *entry)).collect();
            if lost > 0 || !others.is_empty() {
                found.push(format!("the open drawing lost {lost} entries, and has these that it had not: {others:?}"));
            }
        }
        let (named, there) = (rows(doc), keys(doc));
        for (holder, key) in named.iter().filter(|(_, key)| !there.contains(key)) {
            found.push(format!("the row of {holder} names {key}, which is no entry"));
        }
        for (page, id, element, key) in self.shown() {
            // The end event has no settings. A shape that shows no element of the file is another now, and may have kept its row.
            let wanted = element.as_ref().and_then(|element| self.of_elements.get(element));
            if key.as_ref() != wanted && element.is_some() {
                found.push(format!("the shape {id} of page {page}, which shows {element:?}, names {key:?} and not {wanted:?}"));
            }
        }
        let pages = doc.pages.iter().map(|page| (format!("p{}", page.id), &self.of_page));
        for (holder, wanted) in pages.chain([("d".to_owned(), &self.of_drawing)]) {
            if !named.iter().any(|(one, key)| *one == holder && key == wanted) {
                found.push(format!("{holder} lost its row"));
            }
        }
        found
    }

    /// Saves the drawing in one of its formats and opens that file: it has each entry that a row names, and no other. The open drawing keeps all of them. Some changes the `.odg` writer refuses in
    /// words, and leaves the file as it was.
    fn save(&mut self) -> Vec<String> {
        let name = self.one(&NAMES).unwrap();
        let path = self.dir.path(name);
        if let Err(refusal) = self.tried("file.save_as", json!({"path": path, "force": true})) {
            let is_known = name == "a.odg" && refusal.contains(NOT_YET);
            let mut found = if is_known { self.faults() } else { vec![format!("{name} is not written: {refusal}")] };
            found.extend(self.faults_of_file());
            return found;
        }
        self.is_read_again |= self.format == "a.odg" && name == "a.vsdx";
        self.format = name;
        let sorted = |mut keys: Vec<String>| {
            keys.sort();
            keys
        };
        let of_rows = |s: &Session| sorted(rows(doc(s)).into_iter().map(|(_, key)| key).collect());
        let again = opened(&path);
        let mut found = self.faults();
        let (here, there) = (of_rows(&self.s), of_rows(&again));
        if here != there {
            found.push(format!("the rows name {here:?} in the drawing and {there:?} in {name}"));
        }
        let (held, named) = (sorted(keys(doc(&again))), sorted(self.led_to(here)));
        if held != named {
            found.push(format!("{name} has the entries {held:?}, and its rows name {named:?}"));
        }
        found.extend(self.faults_of_file());
        found
    }

    /// `keys`, each once, and those of the entries that these lead to.
    fn led_to(&self, keys: Vec<String>) -> Vec<String> {
        let entries: BTreeMap<&str, &RawElement> = elements(&self.entries).filter_map(|entry| Some((entry.attrs.get("key")?, entry))).collect();
        let (mut open, mut met) = (keys, BTreeSet::new());
        while let Some(key) = open.pop() {
            let names = entries.get(key.as_str()).into_iter().flat_map(|entry| elements(entry)).filter(|el| &*el.name == "names");
            let next: Vec<String> = names.filter_map(|el| el.attrs.get("entry").map(str::to_owned)).collect();
            if met.insert(key) {
                open.extend(next);
            }
        }
        met.into_iter().collect()
    }

    /// What the BPMN file of the drawing says that it should not. A file that is not valid is not written, so that there is one, but for a drawing in which no shape is left that BPMN knows. It
    /// takes the place of the one of the save before, and what was taken out since then is gone from it with no question.
    fn faults_of_file(&mut self) -> Vec<String> {
        let mut found = Vec::new();
        if let Err(refusal) = self.s.execute("file.export", &json!({"path": self.dir.path("tried.bpmn"), "drop_unread": true})) {
            let is_empty = !self.has_elements() && refusal.to_string().contains("no BPMN shape");
            return if is_empty { found } else { vec![format!("the drawing has no BPMN file: {refusal}")] };
        }
        let (file, answer) = exported(&mut self.s);
        found.extend(led_nowhere(&file).into_iter().map(|reference| format!("{reference} names no element of the file")));
        let dir = Dir::new();
        let told = run(&mut Session::isolated(), "file.open", json!({"path": dir.write("out.bpmn", file.as_bytes())}));
        for class in ["bpmn_details_left_out", "bpmn_settings_too_large", "bpmn_reference_unresolved"] {
            found.extend(noted(&told, "imported", class).map(|noted| format!("the file opens with {class} {noted:?}")));
        }
        if settings_classes(&answer).iter().any(|(class, _)| class == "missing") {
            found.push("the summary counts a row that names no entry".to_owned());
        }
        if answer.to_string().contains(SECRET) {
            found.push("the summary holds a word of a setting".to_owned());
        }
        // Only the task and the second resource say it.
        let judge = rows(doc(&self.s)).iter().any(|(holder, _)| holder == "r2");
        let task = &self.of_elements["T"];
        if file.contains(SECRET) && !judge && self.shown().iter().all(|(_, _, _, key)| key.as_ref() != Some(task)) {
            found.push("the file holds a setting that nothing in the drawing has".to_owned());
        }
        found
    }

    /// What of the first file is another once everything is undone.
    fn faults_of_undo(&mut self) -> Vec<String> {
        while self.s.execute("edit.undo", &json!({})).is_ok() {}
        let (file, _) = exported(&mut self.s);
        if file == self.first { Vec::new() } else { vec![format!("the first file was\n{}\nand after Undo it is\n{file}", self.first)] }
    }
}

fn file() -> String {
    MORE.iter().fold(FILE.to_owned(), |file, (old, new)| {
        assert_eq!(file.matches(old).count(), 1, "{old}");
        file.replacen(old, new, 1)
    })
}

fn elements(el: &RawElement) -> impl Iterator<Item = &RawElement> {
    el.children.iter().filter_map(|node| if let RawNode::Element(held) = node { Some(held) } else { None })
}

/// Whether the Shape Data of `sheet` has the row `row`.
fn has_row(sheet: &Sheet, row: &str) -> bool {
    sheet.section(&SectionKey::new("Property", None)).and_then(|section| section.row(&RowKey::name(row))).is_some()
}

/// Takes the walks of a test. A walk ends at its first fault, which is told with everything that was done before it.
fn walks(test: u64) {
    for seed in test * WALKS..(test + 1) * WALKS {
        let mut walk = Walk::new(seed);
        for step in 0..STEPS {
            let found = walk.step();
            assert!(found.is_empty(), "seed {seed}, step {step}\n{}\n{found:#?}", walk.done.join("\n"));
        }
        let mut found = walk.save();
        found.extend(walk.faults_of_undo());
        assert!(found.is_empty(), "seed {seed}, at its end\n{}\n{found:#?}", walk.done.join("\n"));
    }
}
