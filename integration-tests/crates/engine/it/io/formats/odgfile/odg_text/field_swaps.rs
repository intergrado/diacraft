//! A field that comes or goes with the same letters in its place is a change that a save of an `.odg` writes (retext, R10 item 4): the letters
//! of a field and the letters typed are the same, and only the field tells them apart. Every input is built here.

use diacraft_doc::TextPart;
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_table_join::cell_id;
use crate::io::formats::odgfile::odg_table_words::{id_anywhere, one_table, table};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, part_of, rect};

const PAGE_NUMBER: &str = "<text:page-number>1</text:page-number>";
const PAGE_COUNT: &str = "<text:page-count>1</text:page-count>";
const DATE: &str = r#"<text:date text:fixed="false" text:date-value="2026-12-28">12/28/2026</text:date>"#;
const WAYS: [Way; 3] = [Way::Save, Way::SaveAs, Way::Flat];

/// How a drawing is opened and saved.
#[derive(Clone, Copy, Debug)]
enum Way {
    Save,
    SaveAs,
    Flat,
}

/// What a save gave: the drawing's body and the file opened again.
struct Saved {
    body: String,
    back: Session,
}

/// A drawing with the rectangle `box` holding the paragraphs of `text` (paragraphs are apart by a new line), and a second rectangle beside it.
fn drawing(text: &str) -> Drawing {
    let text = text.replace('\n', "</text:p><text:p>");
    Drawing::new().page(&format!("{}{}", rect("box", (2.0, 2.0, 8.0, 4.0), &text), rect("other", (2.0, 8.0, 8.0, 4.0), "")))
}

/// Opens `drawing` in the way `way`, edits it, saves it, finds the save's check clean, and opens the file again.
#[track_caller]
fn trip(drawing: &Drawing, way: Way, edit: &dyn Fn(&mut Session)) -> Saved {
    let dir = Dir::new();
    let (name, bytes) = match way {
        Way::Flat => ("a.fodg", drawing.flat_bytes()),
        Way::Save | Way::SaveAs => ("a.odg", drawing.bytes()),
    };
    dir.write(name, &bytes);
    let mut s = opened(&dir, name);
    edit(&mut s);
    let (said, name) = match way {
        Way::SaveAs => (run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") })), "b.odg"),
        Way::Save | Way::Flat => (run(&mut s, "file.save", json!({})), name),
    };
    assert_eq!((&said["checked"]["done"], &said["checked"]["classes"]), (&json!(true), &json!([])), "{way:?}: {said}");
    let file = dir.read(name);
    let content = match way {
        Way::Flat => String::from_utf8(file).unwrap_or_else(|e| panic!("{e}")),
        Way::Save | Way::SaveAs => part_of(&file, "content.xml"),
    };
    let body = content.split_once("<office:body>").unwrap_or_else(|| panic!("no body: {content}")).1.to_owned();
    Saved { body, back: opened(&dir, name) }
}

fn opened(dir: &Dir, name: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path(name) }));
    s
}

fn id(s: &Session, name: &str) -> u32 {
    id_anywhere(s.document().unwrap_or_else(|| panic!("no drawing")), name)
}

/// The characters the shape `id` shows, fields among them, and the formula of each field.
fn text_of(s: &Session, id: u32) -> (String, Vec<String>) {
    let doc = s.document().unwrap_or_else(|| panic!("no drawing"));
    let shape = doc
        .pages
        .iter()
        .flat_map(|page| page.shapes.walk().map(|(shape, _)| shape))
        .find(|shape| shape.id == id)
        .unwrap_or_else(|| panic!("no shape {id}"));
    let (mut words, mut fields) = (String::new(), Vec::new());
    for part in shape.text.as_ref().map(|text| text.parts.as_slice()).unwrap_or_default() {
        match part {
            TextPart::Chars(chars) => words.push_str(chars),
            TextPart::Fld { ix, text } => {
                words.push_str(text);
                let row = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Field").flat_map(|s| s.rows.iter()).find(|r| r.ix == Some(*ix));
                let formula = row.and_then(|r| r.cells.get("Value")).and_then(|c| c.formula.text());
                fields.push(formula.unwrap_or_default().to_owned());
            }
            _ => {}
        }
    }
    (words, fields)
}

fn set_text(s: &mut Session, name: &str, text: &str) {
    let id = id(s, name);
    run(s, "shape.set_text", json!({ "id": id, "text": text }));
}

/// The fields of the three kinds in `body`, as `(page-number, page-count, date)`.
fn elements(body: &str) -> [usize; 3] {
    let count = |kind: &str| body.matches(&format!("<text:{kind}>")).count() + body.matches(&format!("<text:{kind} ")).count();
    [count("page-number"), count("page-count"), count("date")]
}

fn insert(s: &mut Session, name: &str, category: &str, field: &str, more: Value) -> Value {
    let mut params = json!({ "id": id(s, name), "category": category, "field": field });
    for (key, value) in more.as_object().into_iter().flatten() {
        params[key.as_str()] = value.clone();
    }
    run(s, "text.insert_field", params)
}

/// The year a date field of the picture `yyyy` shows.
fn year() -> String {
    let dir = Dir::new();
    dir.write("y.odg", &drawing("y").bytes());
    let mut s = opened(&dir, "y.odg");
    set_text(&mut s, "box", "");
    let made = insert(&mut s, "box", "date_time", "current", json!({ "format": "yyyy" }));
    made["shown"].as_str().unwrap_or_else(|| panic!("{made}")).to_owned()
}

/// A frozen date as a drawing of another program writes it, with all the attributes it can hold.
fn frozen_date(letters: &str) -> String {
    format!(r#"<text:date text:fixed="true" text:date-value="2026-01-01" style:data-style-name="N37">{letters}</text:date>"#)
}

/// Typed letters taken for the field that shows them: each kind, each way, and the file opened again holds the field.
#[test]
fn a_field_put_in_the_place_of_the_same_letters_is_saved() {
    let year = year();
    let cases = [
        ("page", "page_number", "1", "PAGENUMBER()", json!({})),
        ("page", "page_count", "1", "PAGECOUNT()", json!({})),
        ("date_time", "current", year.as_str(), "NOW()", json!({ "format": "yyyy" })),
    ];
    for (category, field, typed, formula, more) in cases {
        for way in WAYS {
            let saved = trip(&drawing(&format!("Page {typed}")), way, &|s| {
                set_text(s, "box", "Page ");
                insert(s, "box", category, field, more.clone());
            });
            let box_id = id(&saved.back, "box");
            assert_eq!(text_of(&saved.back, box_id), (format!("Page {typed}"), vec![formula.to_owned()]), "{way:?} {field}");
        }
    }
}

/// A field with `to` put in the place of a letter of an `.odg` is saved as a field and not as the same letter, and the file opened again holds the field. **The file's markup keeps the letter**: a new field
/// in a text of the file has no element there, and DiaCraft's data keeps it.
#[test]
fn a_field_with_to_put_in_place_of_a_letter_is_saved_and_not_the_letter() {
    for way in WAYS {
        let saved = trip(&drawing("Page 1 of the plan"), way, &|s| {
            insert(s, "box", "page", "page_number", json!({ "at": 5, "to": 6 }));
        });
        assert_eq!(elements(&saved.body), [0, 0, 0], "{way:?}: {}", saved.body);
        assert!(saved.body.contains("<text:p>Page 1 of the plan</text:p>"), "{way:?}: {}", saved.body);
        let box_id = id(&saved.back, "box");
        assert_eq!(text_of(&saved.back, box_id), ("Page 1 of the plan".to_owned(), vec!["PAGENUMBER()".to_owned()]), "{way:?}: {}", saved.body);
    }
}

/// The other way about: a field of the file taken for the same letters typed, alone, with another line changed, or with the words made bold.
#[test]
fn letters_typed_in_the_place_of_a_field_of_the_file_leave_no_field() {
    let cases = [("1", PAGE_NUMBER), ("1", PAGE_COUNT), ("12/28/2026", DATE)];
    for (typed, element) in cases {
        for way in WAYS {
            let alone = trip(&drawing(&format!("Page {element}")), way, &|s| {
                set_text(s, "box", "Page ");
                set_text(s, "box", &format!("Page {typed}"));
            });
            let other_line = trip(&drawing(&format!("Page {element}\nsecond")), way, &|s| {
                set_text(s, "box", "Page \nsecond");
                set_text(s, "box", &format!("Page {typed}\nchanged"));
            });
            let bold = trip(&drawing(&format!("Page {element}")), way, &|s| {
                set_text(s, "box", "Page ");
                set_text(s, "box", &format!("Page {typed}"));
                let box_id = id(s, "box");
                run(s, "text.format", json!({ "ids": [box_id], "bold": true }));
            });
            for (what, saved, words) in [
                ("alone", alone, format!("Page {typed}")),
                ("another line", other_line, format!("Page {typed}\nchanged")),
                ("bold", bold, format!("Page {typed}")),
            ] {
                assert_eq!(elements(&saved.body), [0, 0, 0], "{way:?} {element} {what}: {}", saved.body);
                let box_id = id(&saved.back, "box");
                assert_eq!(text_of(&saved.back, box_id), (words, Vec::new()), "{way:?} {element} {what}");
            }
        }
    }
}

/// Of two fields one goes and the other keeps its element and attributes.
#[test]
fn a_field_that_stays_keeps_its_element_and_attributes_when_another_goes() {
    let number = r#"<text:page-number text:select-page="current">1</text:page-number>"#;
    let count = r#"<text:page-count style:num-format="1">1</text:page-count>"#;
    let text = format!("Page {number} of {count}");
    for way in WAYS {
        let number_stays = trip(&drawing(&text), way, &|s| {
            set_text(s, "box", "Page  of 1");
            insert(s, "box", "page", "page_number", json!({ "at": 5 }));
        });
        assert!(number_stays.body.contains(number), "{way:?}: {}", number_stays.body);
        assert_eq!(elements(&number_stays.body), [1, 0, 0], "{way:?}: {}", number_stays.body);
        let count_stays = trip(&drawing(&text), way, &|s| {
            set_text(s, "box", "Page 1 of ");
            insert(s, "box", "page", "page_count", json!({}));
        });
        assert!(count_stays.body.contains(count), "{way:?}: {}", count_stays.body);
        assert_eq!(elements(&count_stays.body), [0, 1, 0], "{way:?}: {}", count_stays.body);
        for (saved, formula) in [(number_stays, "PAGENUMBER()"), (count_stays, "PAGECOUNT()")] {
            let box_id = id(&saved.back, "box");
            assert_eq!(text_of(&saved.back, box_id), ("Page 1 of 1".to_owned(), vec![formula.to_owned()]), "{way:?}");
        }
    }
}

/// A field that moves along its paragraph, the letters before and after being the same, keeps its element at its new place.
#[test]
fn a_field_moved_within_its_paragraph_takes_its_element_along() {
    let number = r#"<text:page-number text:select-page="current">1</text:page-number>"#;
    for way in WAYS {
        let saved = trip(&drawing(&format!("{number} of 1")), way, &|s| {
            set_text(s, "box", "1 of ");
            insert(s, "box", "page", "page_number", json!({}));
        });
        assert!(saved.body.contains(&format!("1 of {number}</text:p>")), "{way:?}: {}", saved.body);
        assert_eq!(elements(&saved.body), [1, 0, 0], "{way:?}: {}", saved.body);
        let box_id = id(&saved.back, "box");
        assert_eq!(text_of(&saved.back, box_id), ("1 of 1".to_owned(), vec!["PAGENUMBER()".to_owned()]), "{way:?}");
    }
}

/// A field of one kind put in the place of a field of another kind, the letters the same: the file holds no element of the old kind.
#[test]
fn a_field_of_another_kind_takes_the_place_of_the_field_of_the_file() {
    for way in WAYS {
        let saved = trip(&drawing(&format!("Page {PAGE_COUNT}")), way, &|s| {
            set_text(s, "box", "Page ");
            insert(s, "box", "page", "page_number", json!({}));
        });
        assert_eq!(elements(&saved.body), [0, 0, 0], "{way:?}: {}", saved.body);
        let box_id = id(&saved.back, "box");
        assert_eq!(text_of(&saved.back, box_id), ("Page 1".to_owned(), vec!["PAGENUMBER()".to_owned()]), "{way:?}");
    }
}

/// The same through the field's formula, which changes no character and no part of the text.
#[test]
fn a_field_whose_formula_makes_it_another_kind_takes_no_element_of_the_old_one() {
    for way in WAYS {
        let saved = trip(&drawing(&format!("Page {PAGE_NUMBER}")), way, &|s| {
            let box_id = id(s, "box");
            run(s, "sheet.set_cell", json!({ "id": box_id, "cell": "Fields.Value[1]", "formula": "PAGECOUNT()" }));
        });
        assert_eq!(elements(&saved.body)[0], 0, "{way:?}: {}", saved.body);
        let box_id = id(&saved.back, "box");
        assert_eq!(text_of(&saved.back, box_id), ("Page 1".to_owned(), vec!["PAGECOUNT()".to_owned()]), "{way:?}");
    }
}

/// A frozen date, which the model holds as its letters, goes when a date that follows the clock takes those letters.
#[test]
fn a_frozen_date_goes_when_a_field_takes_its_letters() {
    let year = year();
    let frozen = format!(r#"<text:date text:fixed="true" text:date-value="2026-01-01">{year}</text:date>"#);
    for way in WAYS {
        let saved = trip(&drawing(&format!("Page {frozen}")), way, &|s| {
            set_text(s, "box", "Page ");
            insert(s, "box", "date_time", "current", json!({ "format": "yyyy" }));
        });
        assert_eq!(elements(&saved.body), [0, 0, 0], "{way:?}: {}", saved.body);
        let box_id = id(&saved.back, "box");
        assert_eq!(text_of(&saved.back, box_id), (format!("Page {year}"), vec!["NOW()".to_owned()]), "{way:?}");
    }
}

/// A frozen date goes when a date that follows the clock takes its letters, though another word of the paragraph changes in the same save.
#[test]
fn a_frozen_date_goes_when_a_field_takes_its_letters_and_a_word_changes() {
    let year = year();
    for way in WAYS {
        let saved = trip(&drawing(&format!("Page {} old", frozen_date(&year))), way, &|s| {
            set_text(s, "box", "Page  new");
            insert(s, "box", "date_time", "current", json!({ "format": "yyyy", "at": 5 }));
        });
        assert_eq!(elements(&saved.body), [0, 0, 0], "{way:?}: {}", saved.body);
        let box_id = id(&saved.back, "box");
        assert_eq!(text_of(&saved.back, box_id), (format!("Page {year} new"), vec!["NOW()".to_owned()]), "{way:?}");
    }
}

/// A frozen date goes when a date that follows the clock takes its place and shows other letters: the file never states the old day beside the new letters.
#[test]
fn a_frozen_date_goes_when_a_field_with_other_letters_takes_its_place() {
    let year = year();
    for way in WAYS {
        let saved = trip(&drawing(&format!("Page {}", frozen_date("01/01/2026"))), way, &|s| {
            set_text(s, "box", "Page ");
            insert(s, "box", "date_time", "current", json!({ "format": "yyyy" }));
        });
        assert_eq!(elements(&saved.body), [0, 0, 0], "{way:?}: {}", saved.body);
        let box_id = id(&saved.back, "box");
        assert_eq!(text_of(&saved.back, box_id), (format!("Page {year}"), vec!["NOW()".to_owned()]), "{way:?}");
    }
}

/// A frozen date goes when a field takes some of its letters.
#[test]
fn a_frozen_date_goes_when_a_field_takes_some_of_its_letters() {
    let year = year();
    let letters = format!("01/01/{year}");
    for way in WAYS {
        let saved = trip(&drawing(&format!("Page {}", frozen_date(&letters))), way, &|s| {
            set_text(s, "box", "Page 01/01/");
            insert(s, "box", "date_time", "current", json!({ "format": "yyyy" }));
        });
        assert_eq!(elements(&saved.body), [0, 0, 0], "{way:?}: {}", saved.body);
        let box_id = id(&saved.back, "box");
        assert_eq!(text_of(&saved.back, box_id), (format!("Page {letters}"), vec!["NOW()".to_owned()]), "{way:?}");
    }
}

/// What stays: a frozen date whose paragraph is edited elsewhere, with no field put in its place, keeps its element with all its attributes, byte for byte.
#[test]
fn a_frozen_date_stays_as_the_file_has_it_when_another_word_changes() {
    let frozen = frozen_date("01/01/2026");
    for way in WAYS {
        let saved = trip(&drawing(&format!("Page {frozen} old {PAGE_NUMBER}")), way, &|s| {
            let box_id = id(s, "box");
            run(s, "shape.set_text", json!({ "id": box_id, "start": 16, "end": 19, "text": "new" }));
        });
        assert!(saved.body.contains(&format!("Page {frozen} new {PAGE_NUMBER}")), "{way:?}: {}", saved.body);
    }
}

/// A table's cell, a group's member and a line's label go the same way.
#[test]
fn a_cell_a_member_and_a_label_take_the_letters_for_their_field() {
    let paragraph = format!("<text:p>Page {PAGE_NUMBER}</text:p>");
    let cell = one_table(&table([&paragraph, "<text:p>b</text:p>", "<text:p>c</text:p>", "<text:p>d</text:p>"]));
    let member = Drawing::new().page(&format!(
        "<draw:g draw:name=\"G\">{}{}</draw:g>",
        rect("box", (2.0, 2.0, 8.0, 4.0), &format!("Page {PAGE_NUMBER}")),
        rect("other", (2.0, 8.0, 8.0, 4.0), "")
    ));
    let label = Drawing::new().page(&format!(
        "<draw:line draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"box\" svg:x1=\"2cm\" svg:y1=\"2cm\" svg:x2=\"9cm\" svg:y2=\"2cm\">{paragraph}</draw:line>"
    ));
    for (what, drawing) in [("cell", cell), ("member", member), ("label", label)] {
        let of = |s: &Session| if what == "cell" { cell_id(s, "T", (0, 0)) } else { id(s, "box") };
        for way in WAYS {
            let saved = trip(&drawing, way, &|s| {
                let at = of(s);
                run(s, "shape.set_text", json!({ "id": at, "text": "Page " }));
                run(s, "shape.set_text", json!({ "id": at, "text": "Page 1" }));
            });
            assert_eq!(elements(&saved.body), [0, 0, 0], "{what} {way:?}: {}", saved.body);
            assert_eq!(text_of(&saved.back, of(&saved.back)), ("Page 1".to_owned(), Vec::new()), "{what} {way:?}");
        }
    }
}

/// What stays: an edit of another shape leaves the paragraph's markup as the file has it, its field's element and all.
#[test]
fn an_edit_of_another_shape_leaves_the_fields_markup_as_the_file_has_it() {
    let text = format!("Page {PAGE_NUMBER} of {PAGE_COUNT}, printed {DATE}");
    for way in WAYS {
        let saved = trip(&drawing(&text), way, &|s| set_text(s, "other", "beside"));
        assert!(saved.body.contains(&format!("<text:p>{text}</text:p>")), "{way:?}: {}", saved.body);
    }
}
