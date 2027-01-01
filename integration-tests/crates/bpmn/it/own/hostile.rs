//! Files made to be too much: the limits hold before anything is copied, and nothing of the rest is lost with what is past them.

use diacraft_bpmn::notes::class;
use diacraft_bpmn::{ErrorKind, MAX_ROWS_EACH, MAX_TEXT_CHARS};

use super::{file, node, noted, process, read, said_of, told, try_read};

/// A task with the rows `rows` in one `shapeData`.
fn task(id: &str, rows: &str) -> String {
    format!(r#"<task id="{id}"><extensionElements><y:shapeData>{rows}</y:shapeData></extensionElements></task>"#)
}

fn numbered(count: usize) -> String {
    (0..count).map(|at| format!(r#"<y:row name="R{at}"/>"#)).collect()
}

#[test]
fn an_element_has_as_many_rows_as_a_shape_and_the_first_ones() {
    for (count, held) in [(511, 511), (512, 512), (513, 512), (20_000, 512)] {
        let drawing = read(&process(&task("a", &numbered(count))));
        let rows = said_of(&node(&drawing, "a").label);
        assert_eq!((rows.len(), rows[held - 1].0), (held, format!("R{}", held - 1).as_str()), "{count}");
        assert_eq!(told(&drawing), [class::LAYOUT_MADE]);
    }
    assert_eq!(MAX_ROWS_EACH, 512);
    // Two lists of one element are one.
    let two = task("a", &format!("{}</y:shapeData><y:shapeData>{}", numbered(400), numbered(400)));
    assert_eq!(node(&read(&process(&two)), "a").label.rows.len(), 512);
}

/// A row that is passed over does not take the place of one that is not.
#[test]
fn a_row_that_says_nothing_does_not_count() {
    let rows = format!("{}{}", r#"<y:row value="x"/>"#.repeat(600), numbered(3));
    assert_eq!(node(&read(&process(&task("a", &rows))), "a").label.rows.len(), 3);
}

#[test]
fn a_file_has_two_hundred_thousand_rows_at_the_most() {
    let rows = r#"<y:row name="A"/>"#.repeat(MAX_ROWS_EACH);
    let body: String = (0..400).map(|at| task(&format!("t{at}"), &rows)).collect();
    let drawing = read(&process(&body));
    let held: Vec<usize> = drawing.pages[0].nodes.iter().map(|node| node.label.rows.len()).collect();
    assert_eq!((held.len(), held.iter().sum::<usize>()), (400, 200_000));
    // The elements after the last row are there as ever, without rows.
    assert_eq!((held[0], held[390], held[391]), (512, 320, 0));
}

#[test]
fn a_million_rows_on_one_element_are_refused_in_words() {
    let error = try_read(&process(&task("a", &r#"<y:row name="A"/>"#.repeat(1_000_000)))).unwrap_err();
    assert_eq!(error.kind, ErrorKind::TooLarge);
    assert!(error.words.contains("the file is too large") || error.words.contains("items of XML"), "{error}");
}

#[test]
fn a_value_past_the_limit_of_a_text_is_cut_and_told() {
    let long = "x".repeat(MAX_TEXT_CHARS + 1);
    let drawing = read(&process(&task("a", &format!(r#"<y:row name="A" value="{long}"/><y:row name="B" value="{}"/>"#, &long[1..]))));
    let rows = said_of(&node(&drawing, "a").label);
    assert_eq!(rows, [("A", Some(&long[1..])), ("B", Some(&long[1..]))]);
    assert_eq!(noted(&drawing, class::TEXT_CUT), (1, vec!["a"]));
}

#[test]
fn an_id_of_a_mebibyte_is_refused_and_a_long_one_is_not_kept() {
    let of = |length: usize| {
        let id = "i".repeat(length);
        try_read(&file(&format!(r#"<process id="{id}"><task id="a"/></process>"#)))
    };
    let error = of(1 << 20).unwrap_err();
    assert_eq!((error.kind, error.words.contains("an attribute holds more than")), (ErrorKind::TooLarge, true), "{error}");
    let drawing = of(200_000).unwrap();
    assert_eq!((drawing.pages[0].ids.process.as_ref(), drawing.pages[0].nodes.len()), ("", 1));
}
