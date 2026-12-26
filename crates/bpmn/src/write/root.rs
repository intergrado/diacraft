//! The root of a file and what stands at it.

use diacraft_container::xml::El;

use super::contents::Met;
use super::model::{Called, Data, File, Key, Node, NodeKind, Resource, Task, Work};
use super::part::Part;
use super::says::Says;
use super::settings::may_declare;
use super::writer::Writer;
use crate::names::{BOUNDS, COLOR, DIAGRAM, INSTANCE, MODEL, OWN, POINTS};

/// The namespaces that every file declares, each with its prefix.
pub(super) const SPACES: [(&str, &str); 7] =
    [("bpmn", MODEL), ("bpmndi", DIAGRAM), ("dc", BOUNDS), ("di", POINTS), ("color", COLOR), ("diacraft", OWN), ("xsi", INSTANCE)];

/// The namespace of the elements of a file, when the drawing keeps none.
const TARGET: &str = "urn:app.diacraft:bpmn";

/// Most characters of a namespace that the drawing keeps.
const MOST_CHARS: usize = 1_024;

impl Writer<'_> {
    /// Writes the whole file. `last` is the last child of the root.
    pub(super) fn definitions(&mut self, last: Option<&El>) {
        let at = (Key::Definitions, Part::Itself);
        let file = self.file;
        let target = target(file);
        if let Some(last) = last {
            self.note_named(last);
        }
        self.out.begin("bpmn:definitions");
        for (prefix, space) in SPACES {
            self.out.further_attribute(&format!("xmlns:{prefix}"), space);
        }
        self.out.further_attribute("xmlns", target);
        for (prefix, space) in self.further_declarations() {
            self.out.further_attribute(&format!("xmlns:{prefix}"), space);
        }
        self.meet(at);
        self.id(at);
        self.out.said("name", &file.name);
        self.out.attribute("targetNamespace", target);
        self.out.attribute("exporter", "DiaCraft");
        self.out.attribute("exporterVersion", &file.version);
        self.further_attributes(at);

        self.shared_roots();
        for collaboration in file.pages.iter().filter_map(|page| page.collaboration.as_ref()) {
            self.collaboration(collaboration);
        }
        for process in file.pages.iter().flat_map(|page| &page.processes) {
            self.process(process);
        }
        for page in &file.pages {
            self.diagram(page);
        }
        if let Some(last) = last {
            // Of the relationships the kept ones stand first.
            self.out.kept_children(None);
            self.out.element(last);
        }
        self.out.end();
    }

    /// Writes what the collaborations and the processes refer to.
    fn shared_roots(&mut self) {
        let (file, contents) = (self.file, self.contents);
        for message in &file.messages {
            self.model("bpmn:message", (message.key, Part::Itself), Says::of(message), |writer| writer.out.said("name", &message.name), |_| {});
        }
        self.category();
        for store in &contents.stores {
            self.data_store(store);
        }
        for resource in &file.resources {
            self.resource(resource);
        }
        for met in &contents.met {
            if let Met::Node(node) = met
                && let NodeKind::Activity { work: Work::Call(Called::GlobalTask(task)), .. } = node.kind
                && contents.first_call(node.common.key) == node.common.key
            {
                self.global_task(node, task);
            }
        }
    }

    /// Writes the one category of the file, which holds each value once.
    fn category(&mut self) {
        let contents = self.contents;
        self.out.drop_more(contents.dropped);
        if contents.values.is_empty() {
            return;
        }
        self.model(
            "bpmn:category",
            (Key::Definitions, Part::Category),
            Says::default(),
            |_| {},
            |writer| {
                for (at, value) in contents.values.iter().enumerate() {
                    let at = (Key::Definitions, Part::Value(at));
                    writer.model("bpmn:categoryValue", at, Says::default(), |writer| writer.out.attribute("value", &value.text), |_| {});
                }
            },
        );
    }

    /// Writes the data store behind the reference `store`, with the reference's name.
    fn data_store(&mut self, store: &Data) {
        let named = |writer: &mut Self| writer.out.again(|out| out.said("name", &store.common.name));
        self.model("bpmn:dataStore", (store.common.key, Part::Store), Says::default(), named, |_| {});
    }

    fn resource(&mut self, resource: &Resource) {
        let attributes = |writer: &mut Self| {
            // The schema asks for the name.
            writer.out.attribute("name", &resource.name);
            if resource.is_entity {
                writer.out.attribute("diacraft:kind", "Entity");
            }
        };
        self.model("bpmn:resource", (resource.key, Part::Itself), Says::default(), attributes, |_| {});
    }

    /// Writes the global task that the call activity `node` calls.
    fn global_task(&mut self, node: &Node, task: Task) {
        let name = element_of(task);
        let named = |writer: &mut Self| writer.out.again(|out| out.said("name", &node.common.name));
        self.model(name, (node.common.key, Part::Called), Says::default(), named, |_| {});
    }
}

impl Task {
    /// The local name of the global task of this type. A type that BPMN has none for has a plain one.
    pub fn global_name(self) -> &'static str {
        element_of(self).trim_start_matches("bpmn:")
    }
}

/// The element of a global task.
fn element_of(task: Task) -> &'static str {
    match task {
        Task::User => "bpmn:globalUserTask",
        Task::Manual => "bpmn:globalManualTask",
        Task::Script => "bpmn:globalScriptTask",
        Task::BusinessRule => "bpmn:globalBusinessRuleTask",
        Task::Plain | Task::Service | Task::Send | Task::Receive | Task::InstantiatingReceive => "bpmn:globalTask",
    }
}

/// The namespace of the elements of `file`: the one that the drawing keeps, when it can be the file's.
pub(super) fn target(file: &File) -> &str {
    file.namespace.as_deref().filter(|kept| is_namespace(kept)).unwrap_or(TARGET)
}

/// Whether a namespace that the drawing keeps can be the file's, which declares it as its default one.
pub(crate) fn is_namespace(kept: &str) -> bool {
    !kept.is_empty() && kept.chars().nth(MOST_CHARS).is_none() && !kept.chars().any(char::is_control) && may_declare("", kept)
}
