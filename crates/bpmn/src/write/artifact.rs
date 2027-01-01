//! The artifacts: text annotations, groups and associations.

use super::model::{Artifact, Common, Direction, Key, Text};
use super::part::Part;
use super::says::Says;
use super::writer::Writer;

impl Writer<'_> {
    pub(super) fn artifact(&mut self, artifact: &Artifact) {
        match artifact {
            Artifact::Annotation { common, text } => self.annotation(common, text),
            Artifact::Group { common, value } => self.group(common, value),
            Artifact::Association { common, source, target, direction } => self.association(common, (*source, *target), *direction),
        }
    }

    fn annotation(&mut self, common: &Common, text: &Text) {
        let at = (common.key, Part::Itself);
        self.model(
            "bpmn:textAnnotation",
            at,
            Says::of(common),
            |_| {},
            |writer| {
                if !writer.has_kept(at, "bpmn:text") {
                    writer.out.begin("bpmn:text");
                    writer.out.text(text);
                    writer.out.end();
                }
            },
        );
    }

    fn group(&mut self, common: &Common, value: &Text) {
        let attributes = |writer: &mut Self| {
            if let Some(at) = writer.contents.value(value) {
                writer.refer("categoryValueRef", (Key::Definitions, Part::Value(at)));
            }
        };
        self.model("bpmn:group", (common.key, Part::Itself), Says::of(common), attributes, |_| {});
    }

    fn association(&mut self, common: &Common, (source, target): (Key, Key), direction: Direction) {
        let direction = match direction {
            Direction::None => "None",
            Direction::One => "One",
            Direction::Both => "Both",
        };
        let attributes = |writer: &mut Self| {
            writer.refer("sourceRef", (source, Part::Itself));
            writer.refer("targetRef", (target, Part::Itself));
            writer.out.attribute("associationDirection", direction);
        };
        self.model("bpmn:association", (common.key, Part::Itself), Says::of(common), attributes, |_| {});
    }
}
