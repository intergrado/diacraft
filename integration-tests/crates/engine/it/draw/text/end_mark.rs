//! **The mark at the end of a text**: the last line feed of a `Text`, which draws nothing and has a format of its own. It makes the last line as high as a letter of
//! its size does, a file keeps it, and what is typed at the end of the words is set as the words are. The lines of an `.odg` of another program do not count it.

use diacraft_doc::TextPart;
use diacraft_engine::Session;
use diacraft_render::Renderer;
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::io::formats::odgfile::odg_from_vsdx::{drawing, rect as box_of};
use crate::run;
use crate::support::lines_drawn::{lines_drawn, same_lines};
use crate::support::odg_build::{Dir, Drawing, open_bytes_in, open_drawing, rect_on};

/// Rows of letters of 8 and of 24 points, and lines from the left.
const ROWS: &str = concat!(
    r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.1111111111111111"/></Row><Row IX="1"><Cell N="Size" V="0.3333333333333333"/></Row></Section>"#,
    r#"<Section N="Paragraph"><Row IX="0"><Cell N="SpLine" V="-1.2"/></Row></Section>"#,
);

/// Words of 8 points with a mark of 24.
const MARKED: &str = "<cp IX=\"0\"/>one two<cp IX=\"1\"/>\n";

/// A `.vsdx` file of one box with the `Text` `words`.
fn file(words: &str) -> Vec<u8> {
    drawing(&box_of(1, 3.0, 5.0).replace("<Text>hello</Text>", &format!("{ROWS}<Text>{words}</Text>")))
}

fn height(s: &mut Session, id: u32) -> f64 {
    let answer = run(s, "sheet.evaluate", json!({ "page": 1, "id": id, "formula": "TEXTHEIGHT(TheText,Width)-TopMargin-BottomMargin" }));
    72.0 * answer["value"].as_f64().unwrap_or_else(|| panic!("{answer}"))
}

/// The text of the first shape, each mark of letters as `<row>`.
fn words(s: &Session) -> String {
    let shape = doc(s).pages.get(0).unwrap().shapes.get(0).unwrap();
    let said = |part: &TextPart| match part {
        TextPart::Cp(row) => format!("<{row}>"),
        TextPart::Chars(chars) => chars.to_string(),
        _ => String::new(),
    };
    shape.text.as_ref().unwrap().parts.iter().map(said).collect()
}

fn page_of(bytes: &[u8]) -> Vec<u8> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).expect("a package");
    let name = package.parts().find(|part| part.ends_with("page1.xml")).expect("a page").to_owned();
    package.part(&name).expect("the page").to_vec()
}

#[test]
fn a_mark_larger_than_the_words_makes_their_line_higher_and_every_file_keeps_it() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.vsdx", &file(MARKED));
    assert!((height(&mut s, 1) - 28.8).abs() < 0.02, "{}", height(&mut s, 1));
    let line = Renderer::new().shape_text(doc(&s), 1, 1).expect("the box has words").laid.lines[0].height;
    assert!((line * 72.0 - 28.8).abs() < 1e-6, "the line that the page and the editor of the window have: {line}");
    run(&mut s, "file.save", json!({}));
    assert_eq!(page_of(&dir.read("a.vsdx")), page_of(&file(MARKED)), "a save with no change keeps the text as it is");
    let lines = lines_drawn(&mut s, &dir);
    for format in ["vsdx", "diacraft", "odg"] {
        let path = dir.path(&format!("saved.{format}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        assert_eq!(words(&again), "<0>one two<1>\n", "from the .{format} file");
        assert!((height(&mut again, 1) - 28.8).abs() < 0.02, "{} from the .{format} file", height(&mut again, 1));
        same_lines(&lines_drawn(&mut again, &dir), &lines, &format!("from the .{format} file"));
    }
}

#[test]
fn what_is_typed_at_the_end_of_the_words_is_set_as_they_are_and_not_as_the_mark() {
    let typed = |of: &str, params: serde_json::Value| {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.vsdx", &file(of));
        run(&mut s, "text.insert", params);
        words(&s)
    };
    assert_eq!(typed(MARKED, json!({ "page": 1, "id": 1, "text": "!", "at": 7 })), "<0>one two!<1>\n");
    assert_eq!(typed(MARKED, json!({ "page": 1, "id": 1, "text": "!" })), "<0>one two!<1>\n", "with no place");
    assert_eq!(typed(MARKED, json!({ "page": 1, "id": 1, "text": "!", "at": 8 })), "<0>one two!<1>\n", "behind the mark is before it");
    assert_eq!(typed(MARKED, json!({ "page": 1, "id": 1, "text": "new", "at": 0, "to": 8 })), "<0>new<1>\n", "in place of all of it");
    assert_eq!(typed("<cp IX=\"1\"/>\n", json!({ "page": 1, "id": 1, "text": "new", "at": 0 })), "<1>new\n", "a text of the mark alone");
    assert_eq!(typed("<cp IX=\"0\"/>one\n", json!({ "page": 1, "id": 1, "text": "!" })), "<0>one!\n");
}

/// One size given to every letter is the end's too, and a line of 10 points is 12 points high. Given to a part of them it is not, and the end of 24 points keeps its line 28.8 points high.
#[test]
fn a_size_given_to_every_letter_is_given_to_the_mark_too_and_one_given_to_some_is_not() {
    for (range, points) in [(json!({ "start": 0, "end": 7 }), 12.0), (json!({ "start": 0, "end": 8 }), 12.0), (json!({ "start": 0, "end": 6 }), 28.8)]
    {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.vsdx", &file(MARKED));
        let mut params = json!({ "ids": [1], "page": 1, "size": 10 });
        params.as_object_mut().unwrap().extend(range.as_object().unwrap().clone());
        run(&mut s, "text.format", params);
        assert!((height(&mut s, 1) - points).abs() < 0.02, "{range}: {}", height(&mut s, 1));
    }
}

/// The words of a whole text are copied with the field that ends it, and the mark is no line of the copy.
#[test]
fn a_copy_of_every_letter_takes_the_field_before_the_mark_and_not_the_mark() {
    for (words, end, plain) in [("Page <fld IX=\"0\">7</fld>\n", 5, "Page 7"), ("Page <fld IX=\"0\">7</fld>", 5, "Page 7"), (MARKED, 7, "one two")] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.vsdx", &file(words));
        for params in [json!({ "id": 1, "page": 1 }), json!({ "id": 1, "page": 1, "start": 0, "end": end })] {
            let copy = run(&mut s, "text.copy", params);
            assert_eq!(copy["text"], plain, "{words:?}");
            assert_eq!(copy["html"].as_str().unwrap().matches("<p").count(), 1, "{words:?}: {copy}");
        }
    }
}

/// An `.odg` drawing of another program: the words `one` and `two` in letters of 12 points, in paragraphs whose own letters have `size` points.
fn odg(size: u32) -> Drawing {
    let mut drawing = Drawing::new();
    drawing.auto.push_str(&format!(
        r#"<style:style style:name="Ends" style:family="paragraph"><style:text-properties fo:font-size="{size}pt"/></style:style><style:style style:name="Letters" style:family="text"><style:text-properties fo:font-size="12pt"/></style:style>"#
    ));
    let line = |word: &str| format!(r#"<text:p text:style-name="Ends"><text:span text:style-name="Letters">{word}</text:span></text:p>"#);
    let shape = rect_on("gr1", "box", (2.0, 2.0, 8.0, 4.0), "@").replace("<text:p>@</text:p>", &(line("one") + &line("two")));
    drawing.page(&shape)
}

#[test]
fn the_lines_of_an_odg_drawing_of_another_program_do_not_count_the_ends_of_their_paragraphs() {
    let (dir, plain) = (Dir::new(), Dir::new());
    let large = lines_drawn(&mut open_drawing(&dir, &odg(30)), &dir);
    assert_eq!(large.len(), 2, "{large:?}");
    same_lines(&large, &lines_drawn(&mut open_drawing(&plain, &odg(12)), &plain), "paragraphs of 30 points with letters of 12");
}
