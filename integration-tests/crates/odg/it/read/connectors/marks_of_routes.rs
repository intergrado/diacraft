//! The row that marks the route of a connector as one that DiaCraft may make again is the same on every connector: they share it.

use std::sync::Arc;

use diacraft_doc::Section;

use crate::support::drawing::{Drawing, page, text};

/// `n` connectors, each with the title that `title` gives it.
fn connectors(n: usize, title: impl Fn(usize) -> String) -> Drawing {
    let one = |k: usize| {
        format!(
            r#"<draw:connector svg:x1="{}mm" svg:y1="10mm" svg:x2="{}mm" svg:y2="20mm" svg:viewBox="0 0 1001 1001" svg:d="M{k} 0 L1000 1000">{}</draw:connector>"#,
            k % 1000,
            2 + k % 1000,
            title(k)
        )
    };
    Drawing::a4().page(&(0..n).map(one).collect::<String>())
}

/// Connectors with a title each, whose rows stand beside the mark.
#[cfg(target_os = "linux")]
pub(crate) fn with_titles(n: usize) -> Drawing {
    connectors(n, |k| format!("<svg:title>Flow {k}</svg:title>"))
}

/// The `User` section of each shape of the first page.
fn marks(drawing: &Drawing) -> Vec<Arc<Section>> {
    let (doc, _) = drawing.read();
    let of = |shape: &Arc<diacraft_doc::Shape>| shape.sheet.sections.iter().find(|section| section.name.as_str() == "User").cloned();
    page(&doc, 0).shapes.iter().map(|shape| of(shape).expect("the mark")).collect()
}

#[test]
fn the_connectors_of_a_drawing_share_the_mark_of_their_routes() {
    let marks = marks(&connectors(3, |_| String::new()));
    assert_eq!(marks.len(), 3);
    assert_eq!(marks[0].rows.iter().map(|row| row.name.as_deref()).collect::<Vec<_>>(), [Some("DiaCraftRoute")]);
    assert!(marks.iter().all(|mark| Arc::ptr_eq(mark, &marks[0])));
}

/// A title is a row of the same section: a connector that has one holds a section of its own, and the others' says nothing of it.
#[test]
fn a_connector_with_a_title_holds_the_mark_in_a_section_of_its_own() {
    let drawing = connectors(3, |k| if k == 1 { "<svg:title>Flow</svg:title>".to_owned() } else { String::new() });
    let marks = marks(&drawing);
    assert_eq!(marks.iter().map(|mark| mark.rows.len()).collect::<Vec<_>>(), [1, 2, 1]);
    assert!(Arc::ptr_eq(&marks[0], &marks[2]));
    assert_eq!(text(marks[1].rows[1].cells.get("Value")), "Flow");
}
