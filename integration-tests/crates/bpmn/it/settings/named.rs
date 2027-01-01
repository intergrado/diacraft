//! The ids of the file that stand in a setting and that DiaCraft does not keep.

use diacraft_bpmn::notes::class;

use super::{ACME, diagram, drawn, edge_with, file, file_with, process, read, said, shape};

/// The ids that are said to be named and not kept.
fn named(file: &str) -> Vec<String> {
    let drawing = read(file);
    let noted = drawing.notes.get(class::SETTINGS_NAMES).cloned().unwrap_or_default();
    assert_eq!(noted.count, u64::try_from(noted.cases.len()).unwrap(), "{file}");
    noted.cases
}

/// A diagram of a task T with `content` in its extension element.
fn setting(content: &str) -> String {
    drawn(&format!(r#"<task id="T"><extensionElements>{content}</extensionElements></task><task id="U"/>"#), &shape("T"))
}

#[test]
fn v13_an_id_that_a_shape_keeps_is_not_said() {
    let tasks = r#"<task id="T"><extensionElements><acme:self task="T"/></extensionElements></task><task id="U"><extensionElements><acme:after task="T"/></extensionElements></task>"#;
    let drawing = read(&process(tasks));
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![ACME])]);
}

#[test]
fn v13_the_id_of_a_plane_is_said() {
    let drawing = read(&setting(r#"<acme:x plane="Pla"/>"#));
    assert_eq!(said(&drawing), [(class::SETTINGS_KEPT, 1, vec![ACME]), (class::SETTINGS_NAMES, 1, vec!["Pla"])]);
}

/// The ids of what a drawing has a row for are kept: the root's, a page's, a pool's, a lane's, a shape's and the object's behind it.
#[test]
fn the_ids_that_a_drawing_keeps_are_none_of_them() {
    let ids = ["Defs", "Dia", "Co", "A", "P", "L", "T", "D", "O", "F", "M"];
    let content: String = ids.iter().map(|id| format!(r#"<acme:x to="{id}"/>"#)).collect();
    let model = format!(
        r#"<message id="M"/><collaboration id="Co"><participant id="A" processRef="P"/><participant id="B"/><messageFlow id="F" sourceRef="T" targetRef="B" messageRef="M"/></collaboration>
        <process id="P"><laneSet id="Ls"><lane id="L"/></laneSet><task id="T"><extensionElements>{content}</extensionElements></task><dataObject id="O"/><dataObjectReference id="D" dataObjectRef="O"/></process>"#
    );
    let edge = edge_with("F", r#"messageVisibleKind="initiating""#, "");
    let figures = [["A", "B", "L", "T", "D"].map(shape).concat(), edge].concat();
    let whole = |model: &str| file_with(r#"id="Defs""#, &format!("{model}{}", diagram("Co", &figures)));
    assert_eq!(named(&whole(&model)), Vec::<String>::new());
    // The ids of a figure and of the plane are made anew. That of the lane set is kept with it once something names it.
    let more = r#"<acme:x a="Ls" b="T_1" c="Pla" d="F_1"/></extensionElements>"#;
    assert_eq!(named(&whole(&model.replace("</extensionElements>", more))), ["T_1", "Pla", "F_1"]);
}

/// Only a whole value or a whole text is an id, once however often it stands there, and with CDATA beside it as one text.
#[test]
fn an_id_is_a_whole_value_or_a_whole_text() {
    assert_eq!(named(&setting("<acme:x>Pla</acme:x>")), ["Pla"]);
    assert_eq!(named(&setting("<acme:x>P<![CDATA[la]]></acme:x>")), ["Pla"]);
    assert_eq!(named(&setting(r#"<acme:x a="Pla"><acme:y b="Pla">Pla</acme:y></acme:x>"#)), ["Pla"]);
    assert_eq!(named(&setting(r#"<acme:x a="U"/>"#)), ["U"], "no diagram shows it");
    let others = [r#"<acme:x a="Pla U"/>"#, "<acme:x> Pla</acme:x>", "<acme:x>P<acme:y/>la</acme:x>", "<acme:Pla/>", "<acme:x><!--Pla--></acme:x>"];
    for content in others {
        assert_eq!(named(&setting(content)), Vec::<String>::new(), "{content}");
    }
}

/// An id that another setting gives is that program's own.
#[test]
fn an_id_of_another_program_is_no_part_of_the_file() {
    assert_eq!(named(&setting(r#"<acme:x id="mine"/><acme:y to="mine"/>"#)), Vec::<String>::new());
}

/// What is left out names nothing any more.
#[test]
fn a_setting_that_is_not_kept_names_nothing() {
    let body = r#"<process id="P"><task id="T"/><task id="U"><extensionElements><acme:x plane="Pla"/></extensionElements></task></process>"#;
    assert_eq!(named(&file(&format!("{body}{}", diagram("P", &shape("T"))))), Vec::<String>::new());
}
