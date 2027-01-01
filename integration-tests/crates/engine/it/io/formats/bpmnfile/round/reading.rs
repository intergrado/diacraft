//! What a drawing says of its process: read by the public queries and from the cells of its sheets, never by the code that writes or opens a file.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_doc::Sheet;
use serde_json::json;

use super::on_page::{OnPage, list, made};
use super::said::Said;
use super::settings::Entry;
use super::thing::Thing;
use super::{cells, rows, settings};
use crate::io::formats::bpmnfile::write::elements::Drawing;
use crate::run;

/// The namespace of the elements of a drawing that keeps none.
const NAMESPACE: &str = "urn:app.diacraft:bpmn";

/// The `User` rows that keep an id of the file, whatever holds them.
const ID_ROWS: [&str; 5] = ["bpmn_definitions_id", "bpmn_collaboration_id", "bpmn_diagram_id", "bpmn_process_id", "bpmn_object_id"];

pub(super) struct Reading<'a> {
    pub(super) d: &'a mut Drawing,
    /// Whether the drawing is a file that was opened.
    pub(super) is_opened: bool,
    /// The things read so far, by the id that a file has for each.
    pub(super) things: BTreeMap<String, Thing>,
    /// Every id that the drawing keeps.
    kept: HashSet<String>,
    /// What the drawing keeps of the settings of other programs, by the key of each entry.
    settings: BTreeMap<String, Entry>,
    /// The id of the diagram of each page, and whether the drawing keeps it.
    diagrams: HashMap<u32, (String, bool)>,
    /// The data objects and the data stores that shapes of `things` stand for, by their word and the id that the shapes keep for one.
    stand_for: BTreeMap<(&'static str, String), Vec<String>>,
}

impl<'a> Reading<'a> {
    pub(super) fn of(d: &'a mut Drawing, is_opened: bool) -> Reading<'a> {
        let (mut kept, mut diagrams) = (HashSet::new(), HashMap::new());
        let mut keep = |sheet: &Sheet| kept.extend(ID_ROWS.iter().filter_map(|row| cells::user(sheet, row)).chain(cells::data(sheet, "BpmnId")));
        keep(&d.doc().sheet);
        for page in d.doc().pages.iter() {
            keep(&page.sheet);
            page.shapes.walk().for_each(|(shape, _)| keep(&shape.sheet));
        }
        for page in d.doc().pages.iter().filter(|page| !page.background) {
            let own = cells::user(&page.sheet, "bpmn_diagram_id");
            let is_kept = own.is_some();
            diagrams.insert(page.id, (own.unwrap_or_else(|| made(&kept, format!("diagram_{}", page.id))), is_kept));
        }
        let settings = settings::contents(d.doc());
        Reading { d, is_opened, things: BTreeMap::new(), kept, settings, diagrams, stand_for: BTreeMap::new() }
    }

    /// Reads the drawing, its resources and each page with what stands on it.
    pub(super) fn all(mut self) -> BTreeMap<String, Thing> {
        self.drawing();
        self.resources();
        let pages: Vec<u32> = self.d.doc().pages.iter().filter(|page| !page.background).map(|page| page.id).collect();
        for page in pages {
            let on = OnPage::of(self.d, page, &self.kept, self.is_opened);
            self.page(&on);
            super::pools::tell(&mut self, &on);
            super::elements::tell(&mut self, &on);
            super::flows::tell(&mut self, &on);
        }
        // The id of a data object is a file's own affair: a drawing says which shapes stand for one and the same.
        for ((word, _), sharing) in self.stand_for.iter().filter(|(_, sharing)| sharing.len() > 1) {
            for key in sharing {
                self.things.get_mut(key).unwrap().say(word, sharing.join(", "));
            }
        }
        self.things
    }

    /// Notes that the thing `id`, which is read already, stands for the `word` that its shape keeps the id `object` of.
    pub(super) fn stands_for(&mut self, id: &str, word: &'static str, object: String) {
        let sharing = self.stand_for.entry((word, object)).or_default();
        sharing.push(id.to_owned());
        sharing.sort_unstable();
    }

    /// Adds `thing`, which the file calls `id`. The second thing of an id is told beside the first: a file gives it another id, and counts it.
    pub(super) fn add(&mut self, id: &str, thing: Thing) {
        let mut key = id.to_owned();
        while self.things.contains_key(&key) {
            key.push('\'');
        }
        self.things.insert(key, thing);
    }

    /// The shape `shape` of the page `on`, a `what` that a person calls `name`, with what every shape says: its documentation, its rows, its settings, and what no file has. `names` is what
    /// the thing is called in the file.
    pub(super) fn thing(&mut self, on: &OnPage, shape: u32, (what, name): (&str, &str), names: &[&str]) -> Thing {
        let mut thing = Thing::new(what, name);
        let fields = run(&mut self.d.s, "shapedata.list", json!({"page": on.id, "id": shape, "hidden": true}));
        rows::tell(&mut thing, &rows::fields(&fields), names);
        let doc = self.d.doc();
        let held = cells::shape(doc, on.id, shape);
        thing.hold("settings", self.content(&held.sheet, settings::ROW));
        for (fact, cell) in [("line style", "LinePattern"), ("effect", "ShdwPattern"), ("theme", "ThemeIndex"), ("layer", "LayerMember")] {
            thing.say(fact, cells::cell(&held.sheet, cell).unwrap_or_default());
        }
        let fonts = cells::rows(&held.sheet, "Character");
        let (links, comments) =
            (cells::rows(&held.sheet, "Hyperlink"), doc.comments.iter().filter(|said| (said.page, said.shape) == (on.id, Some(shape))).count());
        for (fact, count) in [("font", fonts), ("links", links), ("comments", comments)] {
            thing.say(fact, if count == 0 { String::new() } else { count.to_string() });
        }
        thing
    }

    /// The name of the page `page` in the file: the id of its diagram.
    pub(super) fn diagram(&self, page: u32) -> String {
        self.diagrams.get(&page).map_or_else(|| format!("no page {page}"), |(id, _)| format!("page {id}"))
    }

    /// The id that `sheet` keeps in the row `row`, or the one that is made of `base`.
    pub(super) fn id(&self, thing: &mut Thing, fact: &str, kept: Option<String>, base: String) {
        thing.name(fact, kept, made(&self.kept, base));
    }

    fn drawing(&mut self) {
        let sheet = &self.d.doc().sheet;
        let mut drawing = Thing::new("the drawing", "");
        self.id(&mut drawing, "id", cells::user(sheet, "bpmn_definitions_id"), "definitions".to_owned());
        drawing.name("namespace", cells::user(sheet, "bpmn_target_namespace"), NAMESPACE);
        drawing.hold("settings", self.content(sheet, settings::ROW));
        self.add("drawing", drawing);
    }

    /// The resources of the drawing's list, and those that a role names and the list lacks. One that has no number is one that a role names, whether the list has it or not.
    fn resources(&mut self) {
        let told = run(&mut self.d.s, "bpmn.resources", json!({}));
        for resource in list(&told["resources"]).iter().chain(list(&told["unlisted"])) {
            let name = resource["name"].as_str().unwrap();
            let mut thing = Thing::new("resource", name);
            let sheet = &self.d.doc().sheet;
            let number = resource["resource"].as_u64().filter(|number| cells::user(sheet, &format!("BpmnResource_{number}")).is_some());
            let id = number.map_or_else(|| format!("resource without a number {name}"), |number| format!("resource_{number}"));
            if let Some(number) = number {
                thing.say("name", name);
                thing.say("kind", resource["kind"].as_str().unwrap());
                thing.hold("settings", self.content(sheet, &format!("BpmnResource_{number}_Settings")));
            }
            self.add(&id, thing);
        }
    }

    fn page(&mut self, on: &OnPage) {
        let fields = run(&mut self.d.s, "shapedata.list", json!({"page": on.id, "hidden": true}));
        let page = cells::page(self.d.doc(), on.id);
        let mut thing = Thing::new("page", &*page.name);
        thing.say("name", &*page.name);
        let (diagram, is_kept) = self.diagrams[&on.id].clone();
        thing.name("id", is_kept.then(|| diagram.clone()), diagram);
        for (fact, row, word) in [("process", "bpmn_process_id", "process"), ("collaboration", "bpmn_collaboration_id", "collaboration")] {
            self.id(&mut thing, fact, cells::user(&page.sheet, row), format!("{word}_{}", on.id));
        }
        thing.hold("settings", self.content(&page.sheet, settings::ROW));
        rows::tell(&mut thing, &rows::fields(&fields), &[]);
        self.add(&self.diagram(on.id), thing);
    }

    /// The entry of settings that the row `row` of `sheet` names, `None` without such a row and for an entry that says nothing.
    fn content(&self, sheet: &Sheet, row: &str) -> Option<Said> {
        match self.settings.get(&cells::user(sheet, row)?) {
            None => Some(Said::Words("an entry that is not there".to_owned())),
            Some(entry) => (!entry.says_nothing()).then(|| Said::Settings(entry.clone())),
        }
    }
}
