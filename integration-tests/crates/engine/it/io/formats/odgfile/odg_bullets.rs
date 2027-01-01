//! The bullets of an `.odg` as LibreOffice Draw sets them: what the window draws after an edit is what the saved file draws reopened, a file that DiaCraft 0.3.0 wrote
//! opens as it did, and the bullets of a drawing of another kind are the same cells in the `.odg` it is saved as.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_drawn_again::{assert_drawn_again, assert_drawn_by_way_of_diacraft, exported};
use crate::io::formats::odgfile::odg_file::save_loose;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing, rect};

/// The words of the three paragraphs of the list of [`law`], and one that is in no list.
const WORDS: [&str; 4] = [
    "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu",
    "nu xi omicron pi rho sigma tau upsilon phi chi psi omega alpha beta",
    "three words here",
    "no list",
];

/// A list as DiaCraft 0.3.0 wrote one: one level, its indents said by its label alignment, and no widths.
const OLD_LIST: &str = r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="•"><style:list-level-properties text:list-level-position-and-space-mode="label-alignment"><style:list-level-label-alignment text:label-followed-by="listtab" fo:text-indent="-0.762cm" fo:margin-left="0.762cm"/></style:list-level-properties></text:list-level-style-bullet></text:list-style>"#;

/// What the window draws of the words and of the bullets: each `<text>` of the export, whole.
fn drawn(svg: &str) -> Vec<String> {
    svg.split("<text").skip(1).map(|text| text.split("</text>").next().unwrap().to_owned()).collect()
}

/// A level of a list style that places its label by widths, at the size `size` says, none for no size.
fn level(n: u32, widths: &str, size: &str) -> String {
    let size = if size.is_empty() { String::new() } else { format!(r#"<style:text-properties fo:font-size="{size}"/>"#) };
    format!(
        r#"<text:list-level-style-bullet text:level="{n}" text:bullet-char="•"><style:list-level-properties {widths}/>{size}</text:list-level-style-bullet>"#
    )
}

/// A box with three levels of a list, whose paragraphs have a margin and a first-line indent of their own, bullets in per cent and of no size, and a line in no list.
fn law() -> Drawing {
    let mut d = Drawing::new();
    d.auto.push_str(
        r#"<style:style style:name="Pm" style:family="paragraph"><style:paragraph-properties fo:margin-left="0.5cm" fo:text-indent="0.3cm"/></style:style>
        <style:style style:name="Ph" style:family="paragraph"><style:paragraph-properties fo:text-indent="-0.6cm"/></style:style>
        <style:style style:name="T1" style:family="text"><style:text-properties fo:font-size="24pt"/></style:style>"#,
    );
    let levels = [
        level(1, r#"text:space-before="0.3cm" text:min-label-width="0.9cm""#, "45%"),
        level(2, r#"text:space-before="1.5cm" text:min-label-width="0.6cm""#, ""),
        level(3, r#"text:space-before="2.4cm" text:min-label-width="0.6cm" text:min-label-distance="0.2cm""#, "100%"),
    ];
    d.auto.push_str(&format!(r#"<text:list-style style:name="L1">{}</text:list-style>"#, levels.concat()));
    let [one, two, three, plain] = WORDS;
    let text = format!(
        r#"<text:list text:style-name="L1"><text:list-item><text:p text:style-name="Pm">{one}</text:p><text:list><text:list-item><text:p text:style-name="Ph">{two}</text:p><text:list><text:list-item><text:p><text:span text:style-name="T1">three</text:span> words here</text:p></text:list-item></text:list></text:list-item></text:list></text:list-item></text:list><text:p>{plain}</text:p>"#
    );
    assert!(three.ends_with("words here"));
    d.page(&rect("A", (1.0, 1.0, 12.0, 12.0), "").replace("<text:p/>", &text))
}

/// The characters of each paragraph of [`WORDS`] in the shape's text.
fn ranges() -> [(usize, usize); 4] {
    let mut at = 0;
    WORDS.map(|words| {
        let from = at;
        at += words.chars().count() + 1;
        (from, at - 1)
    })
}

/// What the Text dialog shows of each paragraph of the shape `id`.
fn settings(s: &mut Session, id: u32) -> Vec<Value> {
    ranges().iter().map(|(from, _)| run(s, "text.settings", json!({ "ids": [id], "start": from }))).collect()
}

fn opened_law(dir: &Dir) -> (Session, u32) {
    let s = open_drawing(dir, &law());
    let id = id_of(s.document().unwrap(), 0, "A");
    (s, id)
}

#[test]
fn odg_bullets_what_the_window_draws_after_an_edit_is_what_the_saved_file_draws() {
    let [first, second, third, _] = ranges();
    let edits = [
        (first, json!({ "bullet": 3 })),
        (first, json!({ "ind_left": 1.0 })),
        (first, json!({ "ind_first": -0.5 })),
        (second, json!({ "text_position": 0.5 })),
        (second, json!({ "bullet_size": 80 })),
        (third, json!({ "bullet_points": 9 })),
        (third, json!({ "indent": "increase" })),
        (second, json!({ "align": "center" })),
        (first, json!({ "bullet": 0 })),
        (ranges()[3], json!({ "bullet": 1 })),
    ];
    for ((start, end), edit) in edits {
        let dir = Dir::new();
        let (mut s, id) = opened_law(&dir);
        let mut params = json!({ "ids": [id], "start": start, "end": end });
        for (name, value) in edit.as_object().unwrap() {
            params[name.as_str()] = value.clone();
        }
        run(&mut s, "text.format", params);
        let shown = settings(&mut s, id);
        assert_drawn_again(&dir, &mut s, drawn, &format!("{edit} on {start}"));
        let mut again = open_bytes_in(&dir, "f.odg", &dir.read("a.odg"));
        let id = id_of(again.document().unwrap(), 0, "A");
        assert_eq!(settings(&mut again, id), shown, "{edit} on {start}: the cells are the same");
    }
}

#[test]
fn odg_bullets_words_typed_in_a_list_are_drawn_again_with_their_cells() {
    let dir = Dir::new();
    let (mut s, id) = opened_law(&dir);
    let [_, (from, to), _, _] = ranges();
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "typed over the second line of the list", "start": from, "end": to }));
    assert_drawn_again(&dir, &mut s, drawn, "typed");
    assert_drawn_by_way_of_diacraft(&dir, &mut s, drawn, "typed");
}

#[test]
fn odg_bullets_a_drawing_kept_as_diacraft_and_saved_as_odg_has_the_cells_it_had() {
    let dir = Dir::new();
    let (mut s, id) = opened_law(&dir);
    let shown = settings(&mut s, id);
    let window = drawn(&exported(&dir, &mut s));
    run(&mut s, "file.save_as", json!({ "path": dir.path("c.diacraft") }));
    let mut own = Session::isolated();
    run(&mut own, "file.open", json!({ "path": dir.path("c.diacraft") }));
    run(&mut own, "file.save_as", json!({ "path": dir.path("d.odg") }));
    let mut again = open_bytes_in(&dir, "e.odg", &dir.read("d.odg"));
    let id = id_of(again.document().unwrap(), 0, "A");
    assert_eq!(settings(&mut again, id), shown);
    assert_eq!(drawn(&exported(&dir, &mut again)), window);
}

/// A shape with two bulleted paragraphs of cells of their own, saved as `name`, opened, saved as an `.odg` and opened again: the cells are those of the file opened from `name`.
fn kept_through(name: &str) {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let id = u32::try_from(
        run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [6.0, 4.0]] }))["id"].as_u64().unwrap(),
    )
    .unwrap();
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "First line of words here\nSecond line of words here" }));
    let whole =
        json!({ "ids": [id], "start": 0, "end": 50, "bullet": 3, "bullet_size": 80, "ind_left": 0.5, "ind_first": -0.25, "text_position": 0.4 });
    run(&mut s, "text.format", whole);
    run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
    let mut from = Session::isolated();
    run(&mut from, "file.open", json!({ "path": dir.path(name) }));
    let first = |s: &Session| s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    let id = first(&from);
    let cells = |s: &mut Session, id: u32| [0, 30].map(|start| run(s, "text.settings", json!({ "ids": [id], "start": start })));
    let had = cells(&mut from, id);
    run(&mut from, "file.save_as", json!({ "path": dir.path("out.odg") }));
    let mut again = open_bytes_in(&dir, "again.odg", &dir.read("out.odg"));
    let id = first(&again);
    assert_eq!(cells(&mut again, id), had, "{name}");
}

#[test]
fn odg_bullets_a_drawing_of_diacraft_saved_as_odg_has_the_cells_it_had() {
    kept_through("own.diacraft");
}

#[test]
fn odg_bullets_a_vsdx_drawing_saved_as_odg_has_the_cells_it_had() {
    kept_through("other.vsdx");
}

#[test]
fn odg_bullets_a_drawio_drawing_saved_as_odg_has_the_cells_it_had() {
    kept_through("other.drawio");
}

#[test]
fn odg_bullets_a_file_diacraft_0_3_0_wrote_opens_as_it_did_and_keeps_its_list() {
    let dir = Dir::new();
    let mut d = Drawing::new();
    d.generator = "DiaCraft/0.3.0".to_owned();
    d.auto.push_str(OLD_LIST);
    let text = r#"<text:list text:style-name="L1"><text:list-item><text:p>One</text:p></text:list-item><text:list-item><text:p>Two</text:p></text:list-item></text:list>"#;
    let shapes = rect("A", (1.0, 1.0, 8.0, 4.0), "").replace("<text:p/>", text) + &rect("B", (10.0, 1.0, 3.0, 2.0), "b");
    let bytes = d.page(&shapes).bytes();
    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    let id = id_of(s.document().unwrap(), 0, "A");
    let shown = run(&mut s, "text.settings", json!({ "ids": [id], "start": 0 }));
    let paragraph = &shown["shapes"][0];
    assert_eq!(paragraph["ind_left"], json!(0.3), "{shown}");
    assert_eq!(paragraph["ind_first"], json!(-0.3), "{shown}");
    assert_eq!(paragraph["text_position"], json!(0.0), "{shown}");
    save_loose(&mut s);
    assert!(dir.read("a.odg") == bytes, "a save with no edit gives the same bytes");
    let other = id_of(s.document().unwrap(), 0, "B");
    run(&mut s, "shape.set_text", json!({ "id": other, "text": "other words" }));
    save_loose(&mut s);
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(OLD_LIST), "{content}");
    assert!(content.contains(text), "{content}");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Zero", "start": 0, "end": 3 }));
    save_loose(&mut s);
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(OLD_LIST), "{content}");
    assert!(content.contains("<text:list text:style-name=\"L1\">"), "{content}");
}
