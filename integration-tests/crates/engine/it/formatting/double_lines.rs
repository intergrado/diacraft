//! Text underlined twice and struck through twice, by command: `text.format` keeps one kind of line at a time, `shape.formatting` tells the four,
//! and the three file types keep them. Through `Session::execute`, as the control channel and MCP call them.

use std::sync::Arc;

use diacraft_doc::{Document, Owner, RowKey, SectionKey, TextPart, Value as CellValue};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::drop_shape;
use crate::support::odg_build::{Dir, Drawing, rect_on};
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

const UNDERLINE: Pair = Pair { single: "underline", double: "double_underline", single_cell: "Style", double_cell: "DblUnderline" };
const STRIKE: Pair = Pair { single: "strike", double: "double_strike", single_cell: "Strikethru", double_cell: "DoubleStrikethrough" };

/// One pair of lines: the two keys of `text.format`, the cell of each and whether the single one is a bit of `Style`.
struct Pair {
    single: &'static str,
    double: &'static str,
    single_cell: &'static str,
    double_cell: &'static str,
}

fn pairs() -> [Pair; 2] {
    [UNDERLINE, STRIKE]
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn ids(s: &Session) -> Vec<u32> {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// A rectangle that holds `text`.
fn shape_with(s: &mut Session, text: &str, x: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x, 4.0);
    run(s, "shape.set_text", json!({"id": id, "text": text}));
    id
}

fn session_with(text: &str) -> (Session, u32) {
    let mut s = blank_session();
    let id = shape_with(&mut s, text, 3.0);
    (s, id)
}

/// `text.format` of shape `id`.
fn format(s: &mut Session, id: u32, mut props: Value) {
    props.as_object_mut().unwrap().insert("ids".to_owned(), json!([id]));
    run(s, "text.format", props);
}

/// What `shape.formatting` says of shape `id`, over `range` when given.
fn look(s: &mut Session, id: u32, range: Option<(usize, usize)>) -> Value {
    let mut params = json!({"ids": [id]});
    if let Some((start, end)) = range {
        params["start"] = json!(start);
        params["end"] = json!(end);
    }
    run(s, "shape.formatting", params)["shapes"][0].clone()
}

/// The four line keys of an answer: underline, double underline, strike, double strike.
fn lines(answer: &Value) -> [Value; 4] {
    ["underline", "double_underline", "strike", "double_strike"].map(|key| answer[key].clone())
}

/// The number the shape's own `Character` row `ix` holds in `name`; 0 when it holds none, which is the root style's.
fn held(s: &Session, id: u32, ix: u32, name: &str) -> Option<f64> {
    let doc = s.document().unwrap();
    let shape = doc.shape(&doc.find_shape(Owner::Page(first_page(s)), id).unwrap()).unwrap();
    let row = shape.sheet.section(&SectionKey::new("Character", None)).and_then(|section| section.row(&RowKey::Ix(ix)))?;
    row.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(CellValue::number)
}

/// Whether the single and the double line of `pair` are on in row `ix`.
fn cells(s: &Session, id: u32, ix: u32, pair: &Pair) -> (bool, bool) {
    let single = held(s, id, ix, pair.single_cell).unwrap_or(0.0);
    let single = if pair.single_cell == "Style" { (single as u32) & 4 != 0 } else { single != 0.0 };
    (single, held(s, id, ix, pair.double_cell).unwrap_or(0.0) != 0.0)
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

/// The drawing and how many steps can be undone: what a command that changes nothing leaves.
fn drawing_of(s: &Session) -> (Option<Document>, usize) {
    (s.document().cloned(), steps(s))
}

/// The single line and the double line are told by `shape.formatting` as `(single, double)`.
fn told(s: &mut Session, id: u32, pair: &Pair) -> (Value, Value) {
    let answer = look(s, id, None);
    (answer[pair.single].clone(), answer[pair.double].clone())
}

#[test]
fn each_kind_takes_the_place_of_the_other_and_false_takes_only_its_own_kind() {
    for pair in pairs() {
        let (mut s, id) = session_with("ab");
        format(&mut s, id, json!({pair.double: true}));
        assert_eq!(cells(&s, id, 0, &pair), (false, true), "{}: double", pair.double);
        assert_eq!(told(&mut s, id, &pair), (json!(false), json!(true)));
        format(&mut s, id, json!({pair.single: true}));
        assert_eq!(cells(&s, id, 0, &pair), (true, false), "{}: single over double", pair.single);
        assert_eq!(told(&mut s, id, &pair), (json!(true), json!(false)));
        // Taking the double line away from single text changes nothing, and is no undo step.
        let before = drawing_of(&s);
        format(&mut s, id, json!({pair.double: false}));
        assert_eq!(drawing_of(&s), before, "{}: false on single", pair.double);
        format(&mut s, id, json!({pair.single: false, pair.double: false}));
        assert_eq!(cells(&s, id, 0, &pair), (false, false));
        assert_eq!(told(&mut s, id, &pair), (json!(false), json!(false)));
        // Both ways round: false takes only its own kind, and nothing is changed by the other's.
        format(&mut s, id, json!({pair.double: true}));
        let before = drawing_of(&s);
        format(&mut s, id, json!({pair.single: false}));
        assert_eq!(drawing_of(&s), before, "{}: false on double", pair.single);
        format(&mut s, id, json!({pair.double: false}));
        assert_eq!(cells(&s, id, 0, &pair), (false, false), "{}: double false on double", pair.double);
        format(&mut s, id, json!({pair.single: true}));
        format(&mut s, id, json!({pair.single: false}));
        assert_eq!(cells(&s, id, 0, &pair), (false, false), "{}: single false on single", pair.single);
        // Asking for what is there is no undo step.
        format(&mut s, id, json!({pair.double: true}));
        let taken = steps(&s);
        format(&mut s, id, json!({pair.double: true}));
        assert_eq!(steps(&s), taken);
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn both_kinds_of_one_line_in_one_call_are_refused_in_words_and_nothing_changes() {
    for pair in pairs() {
        let (mut s, id) = session_with("ab");
        let before = snapshot(&s);
        let params = json!({"ids": [id], pair.single: true, pair.double: true});
        let error = s.execute("text.format", &params).unwrap_err();
        let words = format!("give `{}` or `{}`, not both", pair.single, pair.double);
        assert!(bad_params_msg(&error).contains(&words), "{error}");
        assert_eq!(snapshot(&s), before);
    }
}

#[test]
fn single_beside_double_is_mixed_in_both_keys() {
    for pair in pairs() {
        let (mut s, id) = session_with("abcd");
        format(&mut s, id, json!({"start": 0, "end": 2, pair.single: true}));
        format(&mut s, id, json!({"start": 2, "end": 4, pair.double: true}));
        let all = look(&mut s, id, Some((0, 4)));
        assert_eq!((all[pair.single].clone(), all[pair.double].clone()), (json!("mixed"), json!("mixed")), "{all}");
        let mixed: Vec<&str> = all["mixed"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        assert_eq!(mixed, [pair.single, pair.double]);
        let first = look(&mut s, id, Some((0, 2)));
        assert_eq!((first[pair.single].clone(), first[pair.double].clone()), (json!(true), json!(false)));
        let last = look(&mut s, id, Some((2, 4)));
        assert_eq!((last[pair.single].clone(), last[pair.double].clone()), (json!(false), json!(true)));
    }
}

/// A shape, 1, whose one run has every line cell on, as a file may write it.
fn file_run() -> Session {
    file_text("ab", &[("Style", "4"), ("DblUnderline", "1"), ("Strikethru", "1"), ("DoubleStrikethrough", "1")])
}

/// A shape, 1, whose one run says `text` and holds `cells`, on a root style that states the size of a letter alone.
fn file_text(text: &str, cells: &[(&str, &str)]) -> Session {
    let shape = ShapeBuilder::new(1).text_parts(vec![TextPart::Cp(0), TextPart::Chars(Arc::from(text))]);
    let shape = cells.iter().fold(shape, |shape, (name, value)| shape.row_cell("Character", None, RowKey::Ix(0), name, value));
    let doc: Document = DocBuilder::new()
        .root(|r| r.row_cell("Character", None, RowKey::Ix(0), "Size", "0.1666666666666667"))
        .page(1, PageBuilder::new().shape(shape))
        .build();
    let mut s = blank_session();
    s.edit("fixture", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

#[test]
fn a_run_with_both_cells_on_is_a_double_line_and_taking_the_double_away_clears_both() {
    for pair in pairs() {
        let mut s = file_run();
        assert_eq!(told(&mut s, 1, &pair), (json!(false), json!(true)), "{}", pair.double);
        // The single line is not on to be taken: the run stays as the file has it.
        let taken = steps(&s);
        format(&mut s, 1, json!({pair.single: false}));
        assert_eq!((cells(&s, 1, 0, &pair), steps(&s)), ((true, true), taken), "{}", pair.single);
        format(&mut s, 1, json!({pair.double: false}));
        assert_eq!(cells(&s, 1, 0, &pair), (false, false), "{}", pair.double);
        let mut s = file_run();
        format(&mut s, 1, json!({pair.single: true}));
        assert_eq!(cells(&s, 1, 0, &pair), (true, false), "{}", pair.single);
    }
}

/// The first row of a text leans on the styles, so it names a double cell only when the call asks for one or the text has one. (A row past the first is whole and holds every
/// cell, and so does a copy of a style's row that states it.)
#[test]
fn a_text_with_no_double_line_names_no_double_cell_in_its_first_row() {
    for pair in pairs() {
        let mut s = file_text("abcdef", &[]);
        format(&mut s, 1, json!({"start": 2, "end": 4, pair.single: true}));
        assert_eq!((held(&s, 1, 0, pair.single_cell), held(&s, 1, 0, pair.double_cell)), (Some(0.0), None), "{}", pair.single);
        assert_eq!(cells(&s, 1, 1, &pair), (true, false), "{}", pair.single);
        format(&mut s, 1, json!({"start": 4, "end": 5, pair.double: true}));
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_range_splits_a_run() {
    for pair in pairs() {
        let (mut s, id) = session_with("abcdef");
        format(&mut s, id, json!({"start": 2, "end": 4, pair.single: true}));
        format(&mut s, id, json!({"start": 1, "end": 3, pair.double: true}));
        let spans = [((0, 1), (false, false)), ((1, 3), (false, true)), ((3, 4), (true, false)), ((4, 6), (false, false))];
        for ((start, end), (single, double)) in spans {
            let answer = look(&mut s, id, Some((start, end)));
            assert_eq!((answer[pair.single].clone(), answer[pair.double].clone()), (json!(single), json!(double)), "{start}..{end}: {answer}");
        }
        // A range of the double line over text that holds it alone takes it back.
        format(&mut s, id, json!({"start": 1, "end": 3, pair.double: false}));
        assert_eq!(look(&mut s, id, Some((1, 3)))[pair.double], json!(false));
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn the_members_of_a_group_take_a_double_line() {
    let mut s = blank_session();
    let a = shape_with(&mut s, "a", 2.0);
    let b = shape_with(&mut s, "b", 5.0);
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].as_u64().unwrap()).unwrap();
    format(&mut s, group, json!({"double_underline": true, "double_strike": true}));
    for member in [a, b] {
        assert_eq!(lines(&look(&mut s, member, None)), [json!(false), json!(true), json!(false), json!(true)], "{member}");
    }
}

#[test]
fn undo_and_redo_bring_the_lines_back() {
    let (mut s, id) = session_with("ab");
    format(&mut s, id, json!({"underline": true}));
    format(&mut s, id, json!({"double_underline": true}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(cells(&s, id, 0, &UNDERLINE), (true, false));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(cells(&s, id, 0, &UNDERLINE), (false, true));
}

/// The `text.format` calls that leave a shape in one state each: single, double and none, of both pairs.
fn states() -> Vec<Vec<Value>> {
    let mut states = Vec::new();
    for pair in pairs() {
        states.push(vec![json!({pair.single: true})]);
        states.push(vec![json!({pair.double: true})]);
        states.push(vec![json!({pair.double: true}), json!({pair.single: false, pair.double: false})]);
    }
    states
}

/// What a shape holds and what `shape.formatting` tells of its lines.
fn state_of(s: &mut Session, id: u32) -> (Vec<(bool, bool)>, [Value; 4]) {
    let held = pairs().iter().map(|pair| cells(s, id, 0, pair)).collect();
    (held, lines(&look(s, id, None)))
}

#[test]
fn the_three_file_types_keep_single_double_and_no_line() {
    let dir = Dir::new();
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = blank_session();
        for (n, calls) in states().into_iter().enumerate() {
            let id = shape_with(&mut s, "ab", 2.0 + n as f64);
            for call in calls {
                format(&mut s, id, call);
            }
        }
        // Two kinds side by side in one text.
        let ranged = shape_with(&mut s, "abcd", 9.0);
        format(&mut s, ranged, json!({"start": 0, "end": 2, "underline": true, "double_strike": true}));
        format(&mut s, ranged, json!({"start": 2, "end": 4, "double_underline": true, "strike": true}));
        let made: Vec<_> = ids(&s).into_iter().map(|id| state_of(&mut s, id)).collect();
        let spans = [look(&mut s, ranged, Some((0, 2))), look(&mut s, ranged, Some((2, 4)))].map(|answer| lines(&answer));

        let path = dir.path(&format!("lines.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        let shapes = ids(&back);
        let read: Vec<_> = shapes.iter().map(|id| state_of(&mut back, *id)).collect();
        assert_eq!(read, made, "{ext}");
        let ranged = *shapes.last().unwrap();
        let read_spans = [look(&mut back, ranged, Some((0, 2))), look(&mut back, ranged, Some((2, 4)))].map(|answer| lines(&answer));
        assert_eq!(read_spans, spans, "{ext}");
    }
}

#[test]
fn an_odg_with_a_double_line_opens_with_both_cells_and_one_double_answer() {
    let style = "<style:style style:name=\"T9\" style:family=\"text\"><style:text-properties style:text-underline-style=\"solid\" style:text-underline-type=\"double\" \
                 style:text-line-through-style=\"solid\" style:text-line-through-type=\"double\"/></style:style>";
    let mut drawing = Drawing::new();
    drawing.auto.push_str(style);
    let drawing = drawing.page(&rect_on("gr1", "a", (1.0, 1.0, 4.0, 2.0), "<text:span text:style-name=\"T9\">ab</text:span>"));
    let dir = Dir::new();
    let path = dir.write("old.odg", &drawing.bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let id = ids(&s)[0];
    assert_eq!(cells(&s, id, 0, &UNDERLINE), (false, true));
    assert_eq!(cells(&s, id, 0, &STRIKE), (false, true));
    assert_eq!(lines(&look(&mut s, id, None)), [json!(false), json!(true), json!(false), json!(true)]);
}
