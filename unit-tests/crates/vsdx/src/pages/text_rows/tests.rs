//! The rows of letters, paragraphs and tabs that a shape is written with, where the walk over a drawing decides: marks that are left behind, the end of the looks, and rows that a formula names.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Master, Page, Row, Section, Shape, ShapeList, Text, TextPart, Value};

use super::text_rows;

fn section(name: &str, rows: &[u32]) -> Section {
    let mut section = Section::new(name, None);
    section.rows.extend(rows.iter().map(|ix| Row::indexed(*ix, None, Vec::new())));
    section
}

/// A shape with the rows `rows` of `Character`.
fn shape(id: u32, rows: &[u32], text: Option<&Arc<Text>>) -> Shape {
    let mut shape = Shape::new(id);
    Arc::make_mut(&mut shape.sheet).sections = vec![Arc::new(section("Character", rows))];
    shape.text = text.cloned();
    shape
}

fn text(parts: Vec<TextPart>) -> Arc<Text> {
    Arc::new(Text { parts, ..Text::default() })
}

/// One word, in the first row.
fn one_format() -> Arc<Text> {
    text(vec![TextPart::Cp(0), TextPart::Chars(Arc::from("One"))])
}

/// Two words, the second in the row `ix`.
fn two_formats(ix: u32) -> Arc<Text> {
    text(vec![TextPart::Cp(0), TextPart::Chars(Arc::from("a")), TextPart::Cp(ix), TextPart::Chars(Arc::from("b"))])
}

/// `shape` as one that stands for the shape of master 1.
fn instance(shape: Shape) -> Shape {
    Shape { master: Some(1), ..shape }
}

/// `shape` with the row `ix` of `Character` marked as deleted.
fn marked(mut shape: Shape, ix: u32) -> Shape {
    let sheet = Arc::make_mut(&mut shape.sheet);
    Arc::make_mut(&mut sheet.sections[0]).rows.push(Arc::new(Row { ix: Some(ix), del: true, ..Row::default() }));
    shape
}

/// `shape` with the formula `source` in the cell `name`.
fn with_formula(mut shape: Shape, name: &str, source: &str) -> Shape {
    let cell = Cell::with_formula(source, Some(Value::from_text("0.8")));
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell);
    shape
}

fn drawing(master: Shape, shapes: Vec<Shape>) -> Document {
    let mut doc = Document::empty();
    doc.masters.push(Arc::new(Master { id: 1, shapes: ShapeList::from_vec(vec![Arc::new(master)]), ..Master::default() }));
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc.pages.push(Arc::new(page));
    doc
}

/// `doc` as a save writes it into the file that reads as `held`.
fn saved(doc: &Document, held: Option<&Document>) -> Document {
    text_rows(doc, held).unwrap_or_else(|| doc.clone())
}

/// The rows of the section `name` of `shape`, a deleted one with a minus sign.
fn rows_in(shape: &Shape, name: &str) -> Vec<String> {
    let sections = shape.sheet.sections.iter().filter(|section| section.name.as_str() == name).flat_map(|section| section.rows.iter());
    sections.map(|row| format!("{}{}", if row.del { "-" } else { "" }, row.ix.unwrap())).collect()
}

/// The rows of `Character` that the shape at the place `at` of the page holds.
fn rows(doc: &Document, at: usize) -> Vec<String> {
    rows_in(doc.pages.get(0).unwrap().shapes.get(at).unwrap(), "Character")
}

fn rows_of_the_master(doc: &Document) -> Vec<String> {
    rows_in(doc.master(1).unwrap().shapes.get(0).unwrap(), "Character")
}

// ---- marks that are left behind ------------------------------------------------------------------------------------------------------

/// A master with rows 0 and 1 and the words `words`, the shape 1 that marks the row 1 as deleted, and the shape 2 that uses it.
fn with_a_mark(words: &Arc<Text>) -> Document {
    let shapes = vec![instance(marked(shape(1, &[0], Some(&one_format())), 1)), instance(shape(2, &[0], Some(&two_formats(1))))];
    drawing(shape(5, &[0, 1], Some(words)), shapes)
}

#[test]
fn a_mark_goes_when_the_words_of_the_master_name_its_row_no_more() {
    let (held, doc) = (with_a_mark(&two_formats(1)), with_a_mark(&one_format()));
    for saved in [saved(&doc, Some(&held)), saved(&doc, None)] {
        assert_eq!(rows_of_the_master(&saved), ["0", "1"], "kept for shape 2");
        assert_eq!(rows(&saved, 0), ["0"], "the program shows no word of a shape that deletes a row which its master's words do not use");
        assert_eq!(rows(&saved, 1), ["0"]);
    }
}

#[test]
fn a_mark_on_a_row_that_the_words_of_the_master_name_stays() {
    let held = with_a_mark(&two_formats(1));
    // The master is typed over with other words in the same two formats, and the page changes beside the mark.
    let mut doc = with_a_mark(&text(vec![TextPart::Cp(0), TextPart::Chars(Arc::from("c")), TextPart::Cp(1), TextPart::Chars(Arc::from("d"))]));
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.shapes.push(Arc::new(shape(3, &[0], None)));
    for saved in [saved(&doc, Some(&held)), saved(&doc, None)] {
        assert_eq!(rows(&saved, 0), ["0", "-1"]);
    }
}

#[test]
fn a_mark_stays_when_the_master_is_written_without_the_row_and_when_the_words_of_the_shape_name_it() {
    let alone = |words: &Arc<Text>| drawing(shape(5, &[0, 1], Some(words)), vec![instance(marked(shape(1, &[0], Some(&one_format())), 1))]);
    let saved_alone = saved(&alone(&one_format()), Some(&alone(&two_formats(1))));
    assert_eq!((rows_of_the_master(&saved_alone), rows(&saved_alone, 0)), (vec!["0".to_owned()], vec!["0".to_owned(), "-1".to_owned()]));

    // Without the mark the second word would take the look of the master's row.
    let named = |words: &Arc<Text>| drawing(shape(5, &[0, 1], Some(words)), vec![instance(marked(shape(1, &[0], Some(&two_formats(1))), 1))]);
    let saved_named = saved(&named(&one_format()), Some(&named(&two_formats(1))));
    assert_eq!(
        (rows_of_the_master(&saved_named), rows(&saved_named, 0)),
        (vec!["0".to_owned(), "1".to_owned()], vec!["0".to_owned(), "-1".to_owned()])
    );
}

#[test]
fn a_page_and_a_master_that_the_file_holds_so_keep_a_mark_on_a_row_that_no_words_of_the_master_name() {
    let held = with_a_mark(&one_format());
    assert!(text_rows(&held, Some(&held)).is_none(), "a save with no edit changes nothing");
    // The mark stays too when a shape beside it is new and when the master is typed over with other words of one format.
    let mut doc = with_a_mark(&text(vec![TextPart::Chars(Arc::from("Other"))]));
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.push(Arc::new(shape(3, &[0], None)));
    assert_eq!(rows(&saved(&doc, Some(&held)), 0), ["0", "-1"]);
    assert_eq!(rows(&saved(&doc, None), 0), ["0"], "a new file has none to keep");
}

// ---- a save into the file ------------------------------------------------------------------------------------------------------------

/// The rows of the shape 1 in a new file, in a save into the file `held` and in one with a new shape before it, which moves its place on the page. `of` gives the drawing with `more` shapes before it.
fn in_each_save(held: &Document, of: impl Fn(Vec<Shape>) -> Document) -> [Vec<String>; 3] {
    let moved = of(vec![shape(3, &[0], None)]);
    [rows(&saved(&of(vec![]), None), 0), rows(&saved(&of(vec![]), Some(held)), 0), rows(&saved(&moved, Some(held)), 1)]
}

#[test]
fn a_shape_of_a_master_that_gains_a_format_is_given_the_mark_in_a_save_into_the_file() {
    let of = |master: Shape, before: Vec<Shape>| drawing(master, [before, vec![instance(shape(1, &[0], Some(&one_format())))]].concat());
    let gained = |before: Vec<Shape>| of(shape(5, &[0, 1], Some(&two_formats(1))), before);
    let without_the_row = of(shape(5, &[0], Some(&one_format())), vec![]);
    assert_eq!(in_each_save(&without_the_row, gained), [["0", "-1"]; 3]);
    // The file has the second row in the master and no mark: so it stood there.
    let with_the_row = of(shape(5, &[0, 1], Some(&two_formats(1))), vec![]);
    assert_eq!(in_each_save(&with_the_row, gained), [vec!["0", "-1"], vec!["0"], vec!["0"]]);
}

#[test]
fn a_member_of_a_group_is_given_the_mark_by_the_member_of_the_master_that_the_file_holds() {
    let group = |id: u32, member: Shape| Shape { children: ShapeList::from_vec(vec![Arc::new(member)]), ..shape(id, &[0], None) };
    let of = |member: Shape, before: Vec<Shape>| {
        let card = instance(group(1, Shape { master_shape: Some(6), ..shape(2, &[0], Some(&one_format())) }));
        drawing(group(5, member), [before, vec![card]].concat())
    };
    let held = of(shape(6, &[0], Some(&one_format())), vec![]);
    let doc = of(shape(6, &[0, 1], Some(&two_formats(1))), vec![shape(3, &[0], None)]);
    let saved = saved(&doc, Some(&held));
    let card = saved.pages.get(0).unwrap().shapes.get(1).unwrap();
    assert_eq!(rows_in(card.children.get(0).unwrap(), "Character"), ["0", "-1"]);
}

/// The shape 1 has no words of its own and a row 1 of its own.
#[test]
fn a_row_of_a_shape_that_only_the_words_of_its_master_used_goes_with_them() {
    let of =
        |words: &Arc<Text>, before: Vec<Shape>| drawing(shape(5, &[0, 1], Some(words)), [before, vec![instance(shape(1, &[0, 1], None))]].concat());
    let typed_over = |before: Vec<Shape>| of(&one_format(), before);
    assert_eq!(in_each_save(&of(&two_formats(1), vec![]), typed_over), [["0"]; 3]);
    // No words used the row in the file: it is the file's.
    assert_eq!(in_each_save(&of(&text(vec![TextPart::Chars(Arc::from("Name"))]), vec![]), typed_over), [vec!["0"], vec!["0", "1"], vec!["0", "1"]]);
}

/// Each shape shows the words of its master, a million parts in the file, and asks whether they used its row 1.
#[test]
fn the_words_that_the_master_had_in_the_file_are_charged_for_each_shape_that_showed_them() {
    let mut long = vec![TextPart::Cp(1)];
    long.resize(1_000_000, TextPart::Chars(Arc::from("a")));
    let of = |words: &Arc<Text>| drawing(shape(5, &[0], Some(words)), (1..=22).map(|id| instance(shape(id, &[0, 1], None))).collect());
    let saved = saved(&of(&one_format()), Some(&of(&text(long))));
    let all: Vec<Vec<String>> = (0..22).map(|at| rows(&saved, at)).collect();
    // One look at the words of the master itself, and one for each shape.
    assert_eq!(all.iter().filter(|rows| **rows == ["0"]).count(), 18, "{all:?}");
    assert_eq!(all.iter().filter(|rows| **rows == ["0", "1"]).count(), 4, "the others are written as they are: {all:?}");
}

/// The master holds a row 1 that its own words do not name. In the file the words of shape 1 used it.
#[test]
fn a_row_of_a_master_that_only_the_words_of_its_shapes_used_goes_with_them() {
    let of = |shapes: Vec<Shape>| drawing(shape(5, &[0, 1], Some(&one_format())), shapes);
    let (one, both) = (|id| instance(shape(id, &[0], Some(&one_format()))), |id| instance(shape(id, &[0], Some(&two_formats(1)))));
    let held = of(vec![both(1)]);
    for (what, doc) in [("typed over", of(vec![one(1)])), ("deleted", of(vec![])), ("moved on the page", of(vec![one(3), one(1)]))] {
        assert_eq!(rows_of_the_master(&saved(&doc, None)), ["0"], "{what}, in a new file");
        assert_eq!(rows_of_the_master(&saved(&doc, Some(&held))), ["0"], "{what}, in a save into the file");
    }
    // Another shape uses the row now.
    assert_eq!(rows_of_the_master(&saved(&of(vec![one(1), both(2)]), Some(&held))), ["0", "1"]);
    // Nobody used it in the file: it is the file's.
    assert_eq!(rows_of_the_master(&saved(&of(vec![one(1), one(2)]), Some(&of(vec![one(1)])))), ["0", "1"]);
}

/// The shapes had a million parts of text each in the file, and the first used the row 1 of the master.
#[test]
fn the_words_that_the_shapes_had_in_the_file_are_charged_when_a_master_asks_for_them() {
    let mut long = vec![TextPart::Cp(1)];
    long.resize(1_000_000, TextPart::Chars(Arc::from("a")));
    let long = text(long);
    let of_the_master = |count: u32| {
        let of = |words: &Arc<Text>| {
            drawing(shape(5, &[0, 1], Some(&one_format())), (1..=count).map(|id| instance(shape(id, &[0], Some(words)))).collect())
        };
        rows_of_the_master(&saved(&of(&one_format()), Some(&of(&long))))
    };
    assert_eq!(
        (of_the_master(3), of_the_master(21)),
        (vec!["0".to_owned()], vec!["0".to_owned(), "1".to_owned()]),
        "20,000,000 looks do not hold 21 of them"
    );
}

#[test]
fn a_page_is_held_against_the_first_page_of_its_number_in_the_file() {
    let mut held = drawing(shape(5, &[0], None), vec![shape(1, &[0, 1], Some(&one_format()))]);
    let second = Page { shapes: ShapeList::from_vec(vec![Arc::new(shape(2, &[0], None))]), ..Page::new(1, "Q") };
    held.pages.push(Arc::new(second));
    assert!(text_rows(&held, Some(&held)).is_none(), "a save with no edit changes nothing");
}

// ---- words of a shape's own ----------------------------------------------------------------------------------------------------------

/// The file holds a row 1 in a shape with no words of its own, and the words of its master do not name it. A word is typed over them.
#[test]
fn a_shape_that_gets_its_first_words_of_its_own_is_written_with_the_rows_they_use() {
    let made = |text: Option<&Arc<Text>>| drawing(shape(5, &[0], Some(&one_format())), vec![instance(shape(1, &[0, 1], text))]);
    assert_eq!(rows(&saved(&made(Some(&one_format())), Some(&made(None))), 0), ["0"]);
}

// ---- the end of the looks ------------------------------------------------------------------------------------------------------------

/// Twelve shapes whose words, a million parts each in the file, are typed over. Each holds a row 2 of its own and its master has a row 1; both were used. The looks end between the two questions to
/// the file of the tenth.
#[test]
fn a_shape_that_the_looks_stop_is_written_as_it_is() {
    let master = shape(5, &[0, 1], Some(&two_formats(1)));
    let mut long = vec![TextPart::Cp(1), TextPart::Cp(2)];
    long.resize(1_000_000, TextPart::Chars(Arc::from("a")));
    let made = |text: &Arc<Text>| (1..=12).map(|id| instance(shape(id, &[0, 2], Some(text)))).collect();
    let (held, doc) = (drawing(master.clone(), made(&text(long))), drawing(master, made(&one_format())));
    let saved = saved(&doc, Some(&held));
    let all: Vec<Vec<String>> = (0..12).map(|at| rows(&saved, at)).collect();
    for (at, rows) in all.iter().enumerate() {
        assert!(*rows == ["0", "-1"] || *rows == ["0", "2"], "shape {}: {rows:?} of {all:?}", at + 1);
    }
    assert_eq!((all[0].as_slice(), all[11].as_slice()), (&["0".to_owned(), "-1".to_owned()][..], &["0".to_owned(), "2".to_owned()][..]));
}

/// Each shape has a formula of nearly a million bytes that says the name of a section in a string, so that it is read again for what it names.
#[test]
fn a_shape_whose_formulas_the_looks_do_not_reach_keeps_its_rows() {
    let long = format!("LEN(\"Char{}\")", "x".repeat(990_000));
    let shapes = (1..=22).map(|id| with_formula(shape(id, &[0, 1], Some(&one_format())), "Height", &long)).collect();
    let saved = saved(&drawing(shape(5, &[0], None), shapes), None);
    let all: Vec<Vec<String>> = (0..22).map(|at| rows(&saved, at)).collect();
    assert_eq!(all.iter().filter(|rows| **rows == ["0"]).count(), 19, "20,000,000 looks hold the formulas of 19 shapes: {all:?}");
    assert_eq!(all.iter().filter(|rows| **rows == ["0", "1"]).count(), 3, "the others are written as they are: {all:?}");
}

/// One shape has 330 cells with a formula of a million bytes that says the name of no section: 62,501 looks each.
#[test]
fn the_formulas_that_say_no_section_are_charged_before_they_are_looked_through() {
    let with_cells = |count: usize| {
        let mut one = shape(1, &[0, 1], Some(&one_format()));
        let cell = Cell::with_formula(&format!("LEN(\"{}\")", "x".repeat(999_993)), Some(Value::from_text("1")));
        let cells = &mut Arc::make_mut(&mut one.sheet).cells;
        (0..count).for_each(|at| cells.put(&format!("C{at}"), cell.clone()));
        rows(&saved(&drawing(shape(5, &[0], None), vec![one]), None), 0)
    };
    assert_eq!((with_cells(3), with_cells(330)), (vec!["0".to_owned()], vec!["0".to_owned(), "1".to_owned()]));
}

/// The looks end in the formulas of a master, with some 200,000 left. Twelve shapes stand for it. The shape after them asks for 100,000.
#[test]
fn a_master_whose_formulas_the_looks_do_not_reach_is_not_looked_at_again_for_its_next_shape() {
    let mut master = shape(5, &[0], Some(&one_format()));
    let cell = Cell::with_formula(&format!("LEN(\"Char{}\")", "x".repeat(299_989)), Some(Value::from_text("1")));
    let cells = &mut Arc::make_mut(&mut master.sheet).cells;
    (0..70).for_each(|at| cells.put(&format!("C{at}"), cell.clone()));
    let mut shapes: Vec<Shape> = (1..=12).map(|id| instance(shape(id, &[0, 1], Some(&one_format())))).collect();
    shapes.push(shape(13, &[0, 1], Some(&text(vec![TextPart::Chars(Arc::from("a")); 100_000]))));
    let saved = saved(&drawing(master, shapes), None);
    for at in 0..12 {
        assert_eq!(rows(&saved, at), ["0", "1"], "shape {}: written as it is", at + 1);
    }
    assert_eq!(rows(&saved, 12), ["0"], "the looks that were left are for the others");
}

// ---- rows that a formula names -------------------------------------------------------------------------------------------------------

/// The rows of a shape with one word, the rows 0 and 1 of `Character` and `Paragraph` and `source` in its `Height`.
fn rows_beside(source: &str) -> (Vec<String>, Vec<String>) {
    let mut one = with_formula(shape(1, &[0, 1], Some(&one_format())), "Height", source);
    Arc::make_mut(&mut one.sheet).sections.push(Arc::new(section("Paragraph", &[0, 1])));
    let saved = saved(&drawing(shape(5, &[0], None), vec![one]), None);
    let shape = saved.pages.get(0).unwrap().shapes.get(0).unwrap();
    (rows_in(shape, "Character"), rows_in(shape, "Paragraph"))
}

#[test]
fn a_row_that_a_formula_names_stays() {
    let (first, both) = (vec!["0".to_owned()], vec!["0".to_owned(), "1".to_owned()]);
    for source in
        ["Char.Size[2]*4", "char.size[2]", "Char.Size2", "IF(Width>1,2,MAX(Char.Size[2],1))", "SETATREF(Char.Size[3])", "Sheet.7!Char.Size[2]"]
    {
        assert_eq!(rows_beside(source), (both.clone(), first.clone()), "{source}: every row of the section");
    }
    assert_eq!(rows_beside("Para.IndLeft[2]"), (first.clone(), both.clone()));
    assert_eq!(rows_beside("Para.IndLeft[2]+Char.Size[2]"), (both.clone(), both.clone()));
    // The first row always stays, a text in a formula names nothing, and nor does one that does not parse.
    for source in ["Char.Size[1]*4", "Char.Size", "LEN(\"Char.Size[2]\")", "User.Char.Prompt", "Char.Size[2]*(", "Width*0.5"] {
        assert_eq!(rows_beside(source), (first.clone(), first.clone()), "{source}");
    }
}

#[test]
fn a_formula_in_a_row_of_a_section_names_a_row_too() {
    let mut one = shape(1, &[0, 1], Some(&one_format()));
    let mut user = Section::new("User", None);
    let cell = Cell::with_formula("Char.Size[2]", Some(Value::from_text("0.2")));
    user.rows.push(Arc::new(Row { name: Some(Arc::from("Large")), cells: [(CellName::new("Value"), cell)].into_iter().collect(), ..Row::default() }));
    Arc::make_mut(&mut one.sheet).sections.push(Arc::new(user));
    assert_eq!(rows(&saved(&drawing(shape(5, &[0], None), vec![one]), None), 0), ["0", "1"]);
}

#[test]
fn a_formula_of_the_master_is_one_of_its_shapes_too() {
    let words = one_format();
    // The master's own words name the row 1, and the shape shows one format.
    let master = with_formula(shape(5, &[0, 1], Some(&two_formats(1))), "Height", "Char.Size[2]*4");
    let shapes = vec![instance(shape(1, &[0], Some(&words))), instance(shape(2, &[0, 1], Some(&words)))];
    let doc = saved(&drawing(master, shapes), None);
    assert_eq!((rows(&doc, 0), rows(&doc, 1)), (vec!["0".to_owned()], vec!["0".to_owned(), "1".to_owned()]), "no mark, and the row of its own stays");
    // The master holds no such row, and the shape does.
    let master = with_formula(shape(5, &[0], Some(&words)), "Height", "Char.Size[2]*4");
    assert_eq!(rows(&saved(&drawing(master, vec![instance(shape(1, &[0, 1], Some(&words)))]), None), 0), ["0", "1"]);
}

#[test]
fn a_master_keeps_a_row_that_a_formula_of_its_own_or_of_one_of_its_shapes_names() {
    let words = one_format();
    let spare = || shape(5, &[0, 1], Some(&words));
    let plain = || instance(shape(1, &[0], Some(&words)));
    let of = |master: Shape, shapes: Vec<Shape>| rows_of_the_master(&saved(&drawing(master, shapes), None));
    assert_eq!(of(spare(), vec![plain()]), ["0"]);
    assert_eq!(of(with_formula(spare(), "Height", "Char.Size[2]*4"), vec![plain()]), ["0", "1"]);
    assert_eq!(of(spare(), vec![plain(), with_formula(instance(shape(2, &[0], Some(&words))), "Height", "Char.Size[2]*4")]), ["0", "1"]);
    assert_eq!(of(spare(), vec![plain(), with_formula(shape(2, &[0], Some(&words)), "Height", "Char.Size[2]*4")]), ["0"], "a shape of no master");
    assert_eq!(of(spare(), vec![with_formula(plain(), "Height", "Para.IndLeft[2]")]), ["0"], "another section");
}

// ---- a mark or a row left behind in the file --------------------------------------------------------------------------------------------

/// Shape 1 has no words of its own and shows those of its master, whose second format it reads in a row 1 of its own. The words of the master are typed over with a word of one format.
#[test]
fn a_row_of_a_shape_goes_when_the_words_of_its_master_that_used_it_are_typed_over() {
    let made = |words: &Arc<Text>| drawing(shape(5, &[0, 1], Some(words)), vec![instance(shape(1, &[0, 1], None))]);
    let (held, doc) = (made(&two_formats(1)), made(&one_format()));
    let written = saved(&doc, Some(&held));
    assert_eq!(
        (rows_of_the_master(&written), rows(&written, 0)),
        (vec!["0".to_owned()], vec!["0".to_owned()]),
        "the words of the file used row 1, and none do now"
    );
}

/// The file has a master in one format and a mark on row 1 in shape 1, left from an earlier save. The master is given a second format and typed over again before the next save; shape 2 uses its row 1.
#[test]
fn a_mark_goes_when_its_row_came_to_the_master_and_was_typed_over_between_two_saves() {
    let made = |of_master: &[u32]| {
        let shapes = vec![instance(marked(shape(1, &[0], Some(&one_format())), 1)), instance(shape(2, &[0, 1], Some(&two_formats(1))))];
        drawing(shape(5, of_master, Some(&one_format())), shapes)
    };
    let (held, doc) = (made(&[0]), made(&[0, 1]));
    let written = saved(&doc, Some(&held));
    assert_eq!(rows_of_the_master(&written), ["0", "1"], "kept for shape 2");
    assert_eq!(rows(&written, 0), ["0"], "the words of the master do not name row 1");
}

/// The file has a master in two formats and a shape of it in one, with no mark. The shape is given a row 1 of its own, which none of its words use.
#[test]
fn a_row_that_no_words_use_and_that_the_file_does_not_hold_in_the_shape_is_not_written() {
    let made = |of_shape: &[u32]| drawing(shape(5, &[0, 1], Some(&two_formats(1))), vec![instance(shape(1, of_shape, Some(&one_format())))]);
    let (held, doc) = (made(&[0]), made(&[0, 1]));
    assert!(!rows(&saved(&doc, Some(&held)), 0).contains(&"1".to_owned()), "row 1 of the shape is new, and no words use it");
}

// ---- two pages of one number ---------------------------------------------------------------------------------------------------------

/// Two pages of a damaged file have one number. Only the words of a shape on the second name the row 1 of the master, and the first page has a shape of no master at its place.
#[test]
fn a_row_of_a_master_that_a_shape_on_a_second_page_of_one_number_uses_stays() {
    let mut doc = drawing(shape(5, &[0, 1], Some(&one_format())), vec![shape(1, &[0], Some(&one_format()))]);
    let second = Page { shapes: ShapeList::from_vec(vec![Arc::new(instance(shape(2, &[0], Some(&two_formats(1)))))]), ..Page::new(1, "Q") };
    doc.pages.push(Arc::new(second));
    assert_eq!(rows_of_the_master(&saved(&doc, None)), ["0", "1"], "in a new file");
}

/// The same page alone: its words keep the row.
#[test]
fn a_row_of_a_master_that_a_shape_on_the_only_page_uses_stays() {
    let doc = drawing(shape(5, &[0, 1], Some(&one_format())), vec![instance(shape(2, &[0], Some(&two_formats(1))))]);
    assert_eq!(rows_of_the_master(&saved(&doc, None)), ["0", "1"]);
}

/// The master holds a row 1 that its own words do not name. The first page has a shape of no master, and the second, of the same number, the shapes `second`.
fn on_a_second_page(second: Vec<Shape>) -> Document {
    let mut doc = drawing(shape(5, &[0, 1], Some(&one_format())), vec![shape(1, &[0], Some(&one_format()))]);
    doc.pages.push(Arc::new(Page { shapes: ShapeList::from_vec(second.into_iter().map(Arc::new).collect()), ..Page::new(1, "Q") }));
    doc
}

#[test]
fn a_row_of_a_master_that_a_formula_on_a_second_page_of_one_number_names_stays() {
    let asks = with_formula(instance(shape(2, &[0], Some(&one_format()))), "Height", "Char.Size[2]*4");
    assert_eq!(rows_of_the_master(&saved(&on_a_second_page(vec![asks]), None)), ["0", "1"]);
}

#[test]
fn a_row_of_a_master_that_a_second_page_of_one_number_used_in_the_file_goes_with_its_words() {
    let of = |words: &Arc<Text>| on_a_second_page(vec![instance(shape(2, &[0], Some(words)))]);
    assert_eq!(rows_of_the_master(&saved(&of(&one_format()), Some(&of(&two_formats(1))))), ["0"], "typed over");
    assert_eq!(rows_of_the_master(&saved(&of(&one_format()), Some(&of(&one_format())))), ["0", "1"], "nobody used it in the file either");
}
