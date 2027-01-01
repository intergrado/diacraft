//! The flows of a model: sequence and message flows, associations and data associations.

use diacraft_container::xml::El;

use super::{Documentation, Reader};
use crate::error::Error;
use crate::model::{Condition, Expression, Of};
use crate::raw::{Inside, Owner, RawFlow, Ref, Sort, Tags};
use crate::text::{Gathered, says_something_beside_notes};

impl<'a> Reader<'a> {
    pub(super) fn message_flow(&mut self, el: &'a El) -> Result<(), Error> {
        let at = self.raw.flows.len();
        self.flow(el, Sort::Message, Inside::default())?;
        let message = self.attribute_reference(el, "messageRef");
        if let Some(flow) = self.raw.flows.get_mut(at) {
            flow.message = message;
        }
        Ok(())
    }

    /// Reads a flow whose two ends are attributes.
    pub(super) fn flow(&mut self, el: &'a El, sort: Sort, inside: Inside) -> Result<(), Error> {
        let source = self.reference(el.attr("sourceRef"), "sourceRef");
        let target = self.reference(el.attr("targetRef"), "targetRef");
        self.any_flow(el, sort, inside, vec![source], Some(target))
    }

    /// Reads an association that brings data into an activity or an event, or takes it out.
    pub(super) fn data_association(&mut self, el: &'a El, sort: Sort, inside: Inside) -> Result<(), Error> {
        self.any_flow(el, sort, inside, Vec::new(), None)
    }

    fn any_flow(&mut self, el: &'a El, sort: Sort, inside: Inside, sources: Vec<Ref<'a>>, target: Option<Ref<'a>>) -> Result<(), Error> {
        let at = self.raw.flows.len();
        let id = self.own(el, Owner::Flow(at));
        let rows = self.foreign(el, id)?.rows;
        let settings = self.kept(el, Of::Element, id)?.into_iter().collect();
        let name = self.words(el, "name", id);
        let holds_data = matches!(sort, Sort::Input { .. } | Sort::Output { .. });
        if holds_data {
            self.raw.kept.line(el, at);
        }
        let mut flow = RawFlow {
            id,
            name,
            documentation: "".into(),
            rows,
            sort,
            condition: None,
            sources,
            target,
            message: None,
            inside,
            is_left_out: false,
            tags: Tags::default(),
            settings,
        };
        let mut documentation = Documentation::new();
        self.parts(el, |reader, child| {
            match child.local() {
                "conditionExpression" if matches!(flow.sort, Sort::Sequence(_)) => {
                    reader.own(child, Owner::Other);
                    flow.sort = Sort::Sequence(Condition::Expression);
                    flow.condition = reader.condition(child, id);
                    let place = reader.kept(child, Of::Condition, id)?;
                    reader.raw.kept.put(&mut flow.settings, place);
                }
                "categoryValueRef" if matches!(flow.sort, Sort::Sequence(_)) => {
                    let value = reader.text_reference(child, "categoryValueRef");
                    flow.tags.category_refs.push(value);
                }
                "sourceRef" if holds_data => {
                    let source = reader.text_reference(child, "sourceRef");
                    flow.sources.push(source);
                }
                "targetRef" if holds_data => flow.target = Some(reader.text_reference(child, "targetRef")),
                _ => reader.other(el.local(), child, &mut documentation),
            }
            Ok(())
        })?;
        flow.documentation = self.finish(documentation.gathered, id);
        self.raw.flows.push(flow);
        Ok(())
    }

    /// The condition `el` of the flow called `id`, which has no row and is kept with the flow. One of blanks alone says nothing, and a note on it is a detail and no part of what it says.
    fn condition(&mut self, el: &'a El, id: &str) -> Option<Expression> {
        let mut text = Gathered::new();
        if says_something_beside_notes(el, &mut self.names) {
            text.push_text_beside_notes(el, &mut self.names);
        }
        let expression = Expression { text: self.finish(text, id), language: self.words(el, "language", id) };
        (expression != Expression::default()).then_some(expression)
    }
}
