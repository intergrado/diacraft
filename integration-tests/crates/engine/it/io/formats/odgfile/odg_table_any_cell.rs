//! **Words typed into any cell of any small table**: repeated rows and cells, rows in groups, merged and covered cells, rows shorter than the table or with no cell. Whatever the file
//! says, the words are in the cell they were typed into and in no other when the file is opened again, the rows are as high as they were drawn (but for the room that a cell over several rows gets), and a copy of the table holds the same words.

use diacraft_doc::{CellMark, MemberMark, Shape, TableMark, TextPart};
use diacraft_engine::Session;
use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};
use serde_json::json;

use super::odg_table_join::{CellBox, SAME, picture, set_text};
use super::odg_table_words::{drawing, id_anywhere, open_table, saved_twice};
use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, open_bytes_in};

/// The tables that are tried.
const CASES: u32 = 128;

/// What a file may say of a repeat or a span, and none at all.
const COUNTS: [Option<&str>; 8] = [None, Some("1"), Some("2"), Some("3"), Some(" 2 "), Some("+3"), Some("0"), Some("two")];

/// The styles of the rows, and the height each says in cm: the last says that another program may fit the height to the words.
const ROWS: [(&str, f64); 3] = [("row1", 1.0), ("tall", 1.7), ("fit", 1.2)];

/// What the rows may stand in.
const GROUPS: [&str; 4] = ["", "table-rows", "table-header-rows", "table-row-group"];

/// What the file calls the names of tables: the usual prefix, and one that only the element of the table declares.
const PREFIXES: [&str; 2] = ["table", "t"];

/// What is typed.
const TYPED: [&str; 5] = ["new", "", "a\nb", "a\nb\nc\nd\ne", "x y"];

/// What the cells hold: paragraphs and lists with words and without, and what is not drawn.
const HELD: [&str; 12] = [
    "",
    "<text:p>one</text:p>",
    "<text:p>two</text:p>",
    "<text:p/>",
    "<text:p/><text:p>one</text:p><text:p> </text:p>",
    "<text:p>one</text:p>\n<text:p>two</text:p>",
    "<text:p><text:span>one</text:span><text:s/>two</text:p>",
    "<text:p>&#160;</text:p>",
    "<text:list><text:list-item><text:p>one</text:p></text:list-item><text:list-item><text:p/></text:list-item></text:list>",
    "<text:list><text:list-item><text:p/></text:list-item></text:list><text:p>two</text:p>",
    "<text:soft-page-break/><text:p>one</text:p>",
    "<text:p text:cond-style-name=\"a > b\">one</text:p><!-- <text:p>two</text:p> -->",
];

#[derive(Clone, Debug)]
struct Cell {
    is_covered: bool,
    repeated: Option<&'static str>,
    across: Option<&'static str>,
    down: Option<&'static str>,
    held: &'static str,
}

#[derive(Clone, Debug)]
struct Row {
    group: usize,
    style: usize,
    repeated: Option<&'static str>,
    cells: Vec<Cell>,
}

/// The words of one cell of a table, with its place (row, column).
type CellWords = ((u32, u32), String);

/// A table: its rows, how much higher than they its frame is, and the prefix of its elements.
type Table = (Vec<Row>, f64, &'static str);

/// What is done with a table: what is typed into which of its cells, and whether the drawing is saved before the table is copied.
type Case = (Table, Vec<(usize, &'static str)>, bool);

impl Cell {
    fn markup(&self) -> String {
        let name = if self.is_covered { "covered-table-cell" } else { "table-cell" };
        let (repeated, held) = (attribute("number-columns-repeated", self.repeated), self.held);
        let spans = format!("{}{}", attribute("number-columns-spanned", self.across), attribute("number-rows-spanned", self.down));
        format!("<table:{name} table:style-name=\"ten\"{repeated}{spans}>{held}</table:{name}>")
    }
}

impl Row {
    fn markup(&self) -> String {
        let cells: String = self.cells.iter().map(Cell::markup).collect();
        let (name, repeated) = (ROWS[self.style].0, attribute("number-rows-repeated", self.repeated));
        let start = format!("<table:table-row table:style-name=\"{name}\"{repeated}");
        let row = if cells.is_empty() { format!("{start}/>") } else { format!("{start}>{cells}</table:table-row>") };
        if self.group == 0 { row } else { format!("<table:{0}>{row}</table:{0}>", GROUPS[self.group]) }
    }

    fn columns(&self) -> u32 {
        self.cells.iter().map(|cell| places(cell.repeated)).sum()
    }
}

fn attribute(name: &str, value: Option<&str>) -> String {
    value.map_or_else(String::new, |value| format!(" table:{name}=\"{value}\""))
}

/// How many places a count stands for, as the reader of the grid has it.
fn places(count: Option<&str>) -> u32 {
    let digits = count.map(str::trim).filter(|count| count.bytes().all(|b| b.is_ascii_digit()));
    digits.and_then(|count| count.parse().ok()).unwrap_or(1).max(1)
}

/// The drawing of a table.
fn drawn((rows, higher, prefix): &Table) -> Drawing {
    let columns = rows.iter().map(Row::columns).max().unwrap_or(1).max(1);
    let height: f64 = rows.iter().map(|row| ROWS[row.style].1 * f64::from(places(row.repeated))).sum();
    let inside = format!(
        "<table:table-column table:style-name=\"col3\" table:number-columns-repeated=\"{columns}\"/>{}",
        rows.iter().map(Row::markup).collect::<String>()
    );
    let table = format!(
        "<{prefix}:table xmlns:{prefix}=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\">{}</{prefix}:table>",
        inside.replace("table:", &format!("{prefix}:"))
    );
    let mut drawing = drawing(&format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"T\" svg:width=\"{}cm\" svg:height=\"{}cm\" svg:x=\"2cm\" svg:y=\"2cm\">{table}</draw:frame>",
        3 * columns,
        height * higher
    ));
    drawing.auto.push_str("<style:style style:name=\"ten\" style:family=\"table-cell\"><style:graphic-properties draw:fill=\"none\" fo:padding-top=\"0.1cm\" fo:padding-bottom=\"0.1cm\"/><style:text-properties fo:font-family=\"Liberation Sans\" fo:font-size=\"10pt\"/></style:style>");
    for (name, height) in &ROWS[1..] {
        let is_fitted = *name == "fit";
        drawing.auto.push_str(&format!("<style:style style:name=\"{name}\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"{height}cm\" style:use-optimal-row-height=\"{is_fitted}\"/></style:style>"));
    }
    drawing
}

/// The words of each table of the drawing, cell by cell.
fn tables(s: &Session) -> Vec<Vec<CellWords>> {
    let shapes = s.document().unwrap().pages.iter().flat_map(|page| page.shapes.walk().map(|(shape, _)| shape));
    let groups = shapes.into_iter().filter(|shape| shape.ext.get().is_some_and(|data| TableMark::of(&data.odf).is_some()));
    groups.map(|group| cells(group)).collect()
}

fn cells(group: &Shape) -> Vec<CellWords> {
    let mut cells: Vec<CellWords> = group
        .children
        .iter()
        .filter_map(|member| {
            let Some(MemberMark::Cell(mark)) = member.ext.get().and_then(|data| MemberMark::of(&data.odf)) else { return None };
            let parts = member.text.iter().flat_map(|text| text.parts.iter());
            let words: String = parts.filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect();
            Some(((mark.row, mark.column), words.trim_end_matches('\n').to_owned()))
        })
        .collect();
    cells.sort();
    cells
}

/// The cells of the table that go over several rows.
fn over_rows(s: &Session) -> Vec<CellMark> {
    let doc = s.document().unwrap();
    let table = id_anywhere(doc, "T");
    let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk().map(|(shape, _)| shape));
    let group = shapes.into_iter().find(|shape| shape.id == table).expect("the table");
    let marks = group.children.iter().filter_map(|member| MemberMark::of(&member.ext.get()?.odf));
    marks.filter_map(|mark| if let MemberMark::Cell(cell) = mark { Some(cell) } else { None }).filter(|cell| cell.rows_spanned > 1).collect()
}

/// Whether the cell at `at` of the table begins in its first row and goes over more: another program shows its last row as high as the whole cell, and so does the file opened again.
fn is_shown_higher(s: &Session, at: (u32, u32)) -> bool {
    at.0 == 0 && over_rows(s).iter().any(|cell| (cell.row, cell.column) == at)
}

/// Whether a cell over several rows is higher in the file opened again. Opening can leave its rows lower than its words need: they ask before the rows shrink to the frame. They ask again, with the rows
/// as they were drawn, when the file is opened with the heights that a save wrote.
fn got_room(s: &Session, shown: &[CellBox], opened: &[CellBox]) -> bool {
    let height = |cells: &[CellBox], at: (u32, u32)| cells.iter().find(|cell| cell.0 == at).map_or(0.0, |cell| cell.1[3]);
    over_rows(s).iter().map(|cell| (cell.row, cell.column)).any(|at| height(opened, at) > height(shown, at) + SAME)
}

/// Types into the cells, saves, opens again and copies the table. → what went wrong.
fn played((table, typed, is_saved_first): &Case) -> Result<(), TestCaseError> {
    let dir = Dir::new();
    let mut s = open_table(&dir, &drawn(table));
    let mut wanted = tables(&s).pop().unwrap_or_default();
    prop_assume!(!wanted.is_empty());
    let mut as_drawn = true;
    for (pick, words) in typed {
        let at = pick % wanted.len();
        let place = wanted[at].0;
        set_text(&mut s, "T", place, words);
        (*words).clone_into(&mut wanted[at].1);
        as_drawn &= !is_shown_higher(&s, place);
    }
    prop_assert_eq!(&tables(&s), &vec![wanted.clone()], "in the session");
    let shown = picture(&s, "T");
    if *is_saved_first {
        let bytes = saved_twice(&mut s, &dir, "t.odg");
        let again = open_bytes_in(&dir, "again.odg", &bytes);
        prop_assert_eq!(&tables(&again), &vec![wanted.clone()], "in the file");
        let opened = picture(&again, "T");
        let near = |a: &[f64], b: &[f64]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < SAME);
        let is_same = near(&shown.0, &opened.0) && shown.1.iter().zip(&opened.1).all(|((_, a), (_, b))| near(a, b));
        let is_same = is_same || got_room(&s, &shown.1, &opened.1);
        prop_assert!(!as_drawn || is_same, "drawn as {:?} and opened as {:?}", shown, opened);
    }
    let table = id_anywhere(s.document().unwrap(), "T");
    run(&mut s, "shape.duplicate", json!({ "ids": [table] }));
    save(&mut s);
    let both = open_bytes_in(&dir, "both.odg", &dir.read("t.odg"));
    prop_assert_eq!(tables(&both), vec![wanted.clone(), wanted], "in the table and its copy");
    Ok(())
}

fn count() -> impl Strategy<Value = Option<&'static str>> {
    prop_oneof![2 => Just(None), 3 => proptest::sample::select(&COUNTS[..])]
}

fn cell() -> impl Strategy<Value = Cell> {
    (proptest::bool::weighted(0.3), count(), count(), count(), proptest::sample::select(&HELD[..]))
        .prop_map(|(is_covered, repeated, across, down, held)| Cell { is_covered, repeated, across, down, held })
}

fn row() -> impl Strategy<Value = Row> {
    let cells = proptest::collection::vec(cell(), 0..4);
    (0..GROUPS.len(), 0..ROWS.len(), count(), cells).prop_map(|(group, style, repeated, cells)| Row { group, style, repeated, cells })
}

#[test]
fn words_typed_into_any_cell_of_any_table_are_in_that_cell_alone() {
    let mut seed = [0_u8; 32];
    seed[..8].copy_from_slice(&0x7AB1_E031_u64.to_le_bytes());
    let config = Config { cases: CASES, failure_persistence: None, max_shrink_iters: 400, ..Config::default() };
    let mut runner = TestRunner::new_with_rng(config, TestRng::from_seed(RngAlgorithm::ChaCha, &seed));
    let typed = proptest::collection::vec((0_usize..100, proptest::sample::select(&TYPED[..])), 1..4);
    let table = (proptest::collection::vec(row(), 1..4), proptest::sample::select(&[1.0, 1.4, 0.8][..]), proptest::sample::select(&PREFIXES[..]));
    let cases = (table, typed, any::<bool>());
    if let Err(why) = runner.run(&cases, |case| played(&case)) {
        panic!("{why}");
    }
}

/// A count with white space around it stands for as many places as without (the schema of the file lets it stand there), and one with a sign is no count: the save has to cut the row that the read drew,
/// and the check after the save has to find the words there, whatever prefix the file has for the names of tables.
#[test]
fn a_repeat_counts_alike_for_the_read_and_for_the_save() {
    let one = |repeated| Cell { is_covered: false, repeated, across: None, down: None, held: HELD[1] };
    for (repeated, at) in [(" 2 ", 7), ("+3", 3)] {
        let row = |cells| Row { group: 0, style: 0, repeated: Some(repeated), cells };
        for (is_saved_first, prefix) in [(true, "table"), (false, "table"), (true, "t"), (false, "t")] {
            let table = (vec![row(vec![one(None)]), row(vec![one(Some(repeated)), one(None)])], 1.0, prefix);
            if let Err(why) = played(&(table, vec![(at, "new")], is_saved_first)) {
                panic!("{repeated:?}: {why}");
            }
        }
    }
}

/// A row with fewer cells than the table has columns, or with none, is drawn with empty cells in the places it lacks. What is typed into one of them goes into the file, in the row of that place alone when the
/// row is repeated, and into a copy.
#[test]
fn words_typed_past_the_last_cell_of_a_row_get_a_cell() {
    let one = || Cell { is_covered: false, repeated: None, across: None, down: None, held: HELD[1] };
    let row = |repeated, cells| Row { group: 0, style: 0, repeated, cells };
    let table = (vec![row(None, vec![one(), one(), one()]), row(Some("2"), vec![one()]), row(None, vec![])], 1.0, "table");
    // The three places of the second row but its first, then those of the last.
    for at in [4, 5, 7, 8, 9, 11] {
        for is_saved_first in [true, false] {
            if let Err(why) = played(&(table.clone(), vec![(at, "new")], is_saved_first)) {
                panic!("the place {at}: {why}");
            }
        }
    }
}

/// The words of the cells beside a span that does not fit its table are their own, and those of any cell under a span that fits are drawn with the words of the cell that covers it: the save
/// takes the same cells for covered as the read, whatever their element is called.
#[test]
fn a_save_takes_the_cells_for_covered_that_the_read_does() {
    let cell = |is_covered, across, held| Cell { is_covered, repeated: None, across, down: None, held };
    let spans: [(&str, bool, &[&str]); 3] = [("3", true, &["one", "two"]), ("2", false, &["one\ntwo"]), ("2", true, &["one\ntwo"])];
    for (across, is_covered, both) in spans {
        let table = (
            vec![Row { group: 0, style: 0, repeated: None, cells: vec![cell(false, Some(across), HELD[1]), cell(is_covered, None, HELD[2])] }],
            1.0,
            "table",
        );
        let shown = tables(&open_table(&Dir::new(), &drawn(&table))).pop().expect("the table");
        assert_eq!(shown.iter().map(|(_, words)| words.as_str()).collect::<Vec<_>>(), both);
        for is_saved_first in [true, false] {
            if let Err(why) = played(&(table.clone(), vec![(0, "new")], is_saved_first)) {
                panic!("a span of {across}, covered {is_covered}: {why}");
            }
        }
    }
}

/// A processing instruction of the file's own that reads as the mark of a cell's place keeps none of the words of a copy.
#[test]
fn an_instruction_of_the_files_own_takes_no_words_of_a_copy() {
    let dir = Dir::new();
    let one = Cell { is_covered: false, repeated: None, across: None, down: None, held: HELD[1] };
    let mut drawing = drawn(&(vec![Row { group: 0, style: 0, repeated: None, cells: vec![one] }], 1.0, "table"));
    drawing.pages = drawing.pages.replacen("<table:table-row", "<?note <!--diacraft paragraphs of cell 0-->?><table:table-row", 1);
    let mut s = open_table(&dir, &drawing);
    set_text(&mut s, "T", (0, 0), "new");
    save(&mut s);
    let table = id_anywhere(s.document().unwrap(), "T");
    run(&mut s, "shape.duplicate", json!({ "ids": [table] }));
    save(&mut s);
    let both = open_bytes_in(&dir, "both.odg", &dir.read("t.odg"));
    assert_eq!(tables(&both), vec![vec![((0, 0), "new".to_owned())]; 2]);
}
