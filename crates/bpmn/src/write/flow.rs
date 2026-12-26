//! The sequence flows and their conditions.

use super::model::Sequence;
use super::part::Part;
use super::says::Says;
use super::writer::Writer;

impl Writer<'_> {
    pub(super) fn sequence_flow(&mut self, flow: &Sequence) {
        let (common, key) = (&flow.common, flow.common.key);
        let attributes = |writer: &mut Self| {
            writer.out.said("name", &common.name);
            writer.refer("sourceRef", (flow.source, Part::Itself));
            writer.refer("targetRef", (flow.target, Part::Itself));
        };
        self.model("bpmn:sequenceFlow", (key, Part::Itself), Says::of(common), attributes, |writer| {
            writer.categories(common);
            let Some(condition) = &flow.condition else { return };
            let attributes = |writer: &mut Self| {
                writer.out.attribute("xsi:type", "bpmn:tFormalExpression");
                writer.out.said("language", &condition.language);
            };
            let at = (key, Part::Condition);
            writer.element("bpmn:conditionExpression", at, attributes, |writer| {
                // Its text is the expression to the last blank, so what is kept stands before it with no blank round it.
                let kept = writer.kept_content(at);
                if !kept.is_empty() {
                    writer.out.inline("bpmn:extensionElements", kept);
                }
                writer.out.text(&condition.text);
            });
        });
    }
}
