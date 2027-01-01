//! Data: what stands in a process, and what goes into an activity or an event and comes out of it.

use super::contents::is_port;
use super::model::{Data, DataFlow, DataKind, Key, Node, Process, Text};
use super::part::{Part, Place, association};
use super::says::Says;
use super::writer::Writer;

impl Writer<'_> {
    /// Writes the data objects behind the references of the process or sub-process `of`.
    pub(super) fn data_objects(&mut self, of: Key) {
        for object in self.contents.objects(of) {
            let attributes = |writer: &mut Self| {
                if object.is_collection {
                    writer.out.attribute("isCollection", "true");
                }
            };
            self.model("bpmn:dataObject", (object.first, Part::Object), Says::default(), attributes, |_| {});
        }
    }

    /// Writes a reference to a data object or a data store.
    pub(super) fn data_reference(&mut self, data: &Data) {
        let (common, key) = (&data.common, data.common.key);
        let first = self.contents.first(key);
        let (element, name, behind, state) = match &data.kind {
            DataKind::Object { state, .. } => ("bpmn:dataObjectReference", "dataObjectRef", Part::Object, Some(state)),
            DataKind::Store { .. } => ("bpmn:dataStoreReference", "dataStoreRef", Part::Store, None),
            DataKind::Input { .. } | DataKind::Output { .. } => return,
        };
        let attributes = |writer: &mut Self| {
            writer.out.said("name", &common.name);
            writer.refer(name, (first, behind));
        };
        self.model(element, (key, Part::Itself), Says::of(common), attributes, |writer| {
            writer.categories(common);
            if let Some(state) = state {
                writer.state(key, state);
            }
        });
    }

    /// Writes the inputs and outputs of a process.
    pub(super) fn process_data(&mut self, process: &Process) {
        let is_input = |data: &&Data| matches!(data.kind, DataKind::Input { .. });
        let ports = || process.content.data.iter().filter(|data| is_port(data));
        let own = |data: &Data| (data.common.key, Part::Itself);
        let inputs: Vec<Place> = ports().filter(is_input).map(own).collect();
        let outputs: Vec<Place> = ports().filter(|data| !is_input(data)).map(own).collect();
        self.specification(process.common.key, &inputs, &outputs, |writer| {
            for data in ports().filter(is_input).chain(ports().filter(|data| !is_input(data))) {
                writer.process_port(data);
            }
        });
    }

    fn process_port(&mut self, data: &Data) {
        let (element, is_collection, state) = match &data.kind {
            DataKind::Input { is_collection, state } => ("bpmn:dataInput", *is_collection, state),
            DataKind::Output { is_collection, state } => ("bpmn:dataOutput", *is_collection, state),
            DataKind::Object { .. } | DataKind::Store { .. } => return,
        };
        let (common, key) = (&data.common, data.common.key);
        let attributes = |writer: &mut Self| {
            writer.out.said("name", &common.name);
            if is_collection {
                writer.out.attribute("isCollection", "true");
            }
        };
        self.model(element, (key, Part::Itself), Says::of(common), attributes, |writer| writer.state(key, state));
    }

    /// Writes what goes into the activity `node` and comes out of it: its specification, and then the associations.
    pub(super) fn activity_data(&mut self, node: &Node) {
        let (inputs, outputs) = (self.own_ports(&node.inputs, true), self.own_ports(&node.outputs, false));
        self.specification(node.common.key, &inputs, &outputs, |writer| {
            writer.ports(&inputs, true);
            writer.ports(&outputs, false);
        });
        self.data_associations(node);
    }

    /// Writes what comes out of an event that catches, or goes into one that throws, with its one set.
    pub(super) fn event_data(&mut self, node: &Node, catches: bool) {
        let flows = if catches { &node.outputs } else { &node.inputs };
        if flows.is_empty() {
            return;
        }
        let ports = self.own_ports(flows, !catches);
        self.ports(&ports, !catches);
        self.data_associations(node);
        // The names of its own stand in a set that is kept.
        let set = if catches { "bpmn:outputSet" } else { "bpmn:inputSet" };
        if !ports.is_empty() && !self.has_kept((node.common.key, Part::Itself), set) {
            self.set(node.common.key, &ports, !catches);
        }
    }

    /// What the data associations `flows` end on at their activity or event, where the writer makes it there.
    fn own_ports(&self, flows: &[DataFlow], is_input: bool) -> Vec<Place> {
        flows.iter().map(|flow| association(flow, is_input).1).filter(|port| self.makes(*port)).collect()
    }

    /// Writes the specification of a process or an activity that has data, with its two sets. `content` writes the inputs and the outputs.
    fn specification(&mut self, of: Key, inputs: &[Place], outputs: &[Place], content: impl FnOnce(&mut Self)) {
        if inputs.is_empty() && outputs.is_empty() {
            return;
        }
        self.model(
            "bpmn:ioSpecification",
            (of, Part::Io),
            Says::default(),
            |_| {},
            |writer| {
                content(writer);
                writer.set(of, inputs, true);
                writer.set(of, outputs, false);
            },
        );
    }

    fn ports(&mut self, ports: &[Place], is_input: bool) {
        for port in ports {
            self.model(if is_input { "bpmn:dataInput" } else { "bpmn:dataOutput" }, *port, Says::default(), |_| {}, |_| {});
        }
    }

    /// Writes the set of the inputs or of the outputs of `of`.
    fn set(&mut self, of: Key, ports: &[Place], is_input: bool) {
        let (element, part, names) =
            if is_input { ("bpmn:inputSet", Part::Inputs, "bpmn:dataInputRefs") } else { ("bpmn:outputSet", Part::Outputs, "bpmn:dataOutputRefs") };
        self.model(
            element,
            (of, part),
            Says::default(),
            |_| {},
            |writer| {
                for port in ports {
                    writer.refer_in(names, *port);
                }
            },
        );
    }

    fn data_associations(&mut self, node: &Node) {
        node.inputs.iter().for_each(|flow| self.data_association(flow, true));
        node.outputs.iter().for_each(|flow| self.data_association(flow, false));
    }

    fn data_association(&mut self, flow: &DataFlow, is_input: bool) {
        let (own, port) = association(flow, is_input);
        let (element, at_port) =
            if is_input { ("bpmn:dataInputAssociation", "bpmn:targetRef") } else { ("bpmn:dataOutputAssociation", "bpmn:sourceRef") };
        self.model(
            element,
            own,
            Says::of(&flow.common),
            |_| {},
            |writer| {
                for name in ["bpmn:sourceRef", "bpmn:targetRef"] {
                    // An end as the opened file named it stands there for the writer's own.
                    if writer.has_kept(own, name) {
                        continue;
                    }
                    if name == at_port {
                        writer.refer_to_port(name, port);
                    } else {
                        writer.refer_in(name, (flow.data, Part::Itself));
                    }
                }
            },
        );
    }

    fn state(&mut self, of: Key, state: &Text) {
        if !state.is_empty() {
            self.model("bpmn:dataState", (of, Part::State), Says::default(), |writer| writer.out.attribute("name", state), |_| {});
        }
    }
}
