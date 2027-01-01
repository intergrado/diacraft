//! The workbook writer: what this crate's reader reads back, the bytes, the limits and the parts of the package.

use diacraft_container::xml::{El, parse, xml_char};
use diacraft_container::zip::Archive;
use diacraft_data::{
    Book, BookWritten, Cell, Column, ColumnFormat, Datum, Error, Format, MAX_BOOK_ROWS, MAX_COLUMNS, MAX_FIELD_CHARS, MAX_SHEETS, Sheet, Source,
    Width, write_book,
};
use diacraft_opc::{Limits, Package};
use proptest::prelude::*;
use proptest::test_runner::{RngAlgorithm, TestCaseError, TestRng, TestRunner};

/// A cap no book of these tests reaches.
const CAP: usize = 1 << 24;

fn column(heading: &str, format: ColumnFormat) -> Column {
    Column { heading: heading.to_owned(), width: Width::FromTexts, format }
}

fn sheet(name: &str, headings: &[&str], rows: Vec<Vec<Datum>>) -> Sheet {
    let columns = headings.iter().map(|h| column(h, ColumnFormat::General)).collect();
    Sheet { name: name.to_owned(), heading_row: true, columns, rows }
}

fn text(value: &str) -> Datum {
    Datum::Text(value.to_owned())
}

fn cell(value: &str) -> Cell {
    Cell::Text(value.into())
}

fn written(sheets: Vec<Sheet>) -> BookWritten {
    write_book(&Book { sheets }, CAP).unwrap()
}

fn refusal(sheets: Vec<Sheet>) -> Result<(), Error> {
    write_book(&Book { sheets }, CAP).map(|_| ())
}

fn opened(bytes: &[u8]) -> Source {
    Source::open(Format::Xlsx, bytes).unwrap()
}

/// Every row of the sheet at `index` as the reader gives it, the heading row among them.
fn rows_of(bytes: &[u8], index: usize) -> Vec<Vec<Cell>> {
    opened(bytes).table(index, false).unwrap().rows
}

fn names_of(bytes: &[u8]) -> Vec<String> {
    opened(bytes).choices().iter().map(|choice| choice.name.clone()).collect()
}

fn part(bytes: &[u8], name: &str) -> El {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    parse(package.part(name).unwrap_or_else(|| panic!("no part {name}"))).unwrap()
}

#[test]
fn a_book_of_two_sheets_reads_back_with_its_names_headings_texts_and_numbers() {
    let long = "x".repeat(32_768);
    let texts = ["=1+1", "+1", "-1", "@x", "  padded  ", "one\ntwo", "a\r\nb", r#"<&>""#, "a\u{1}b\u{fffe}c", "ok \u{1f389}", &long, "_x000D_"];
    let mut kept = texts.map(cell);
    kept[8] = cell("abc");
    kept[10] = cell(&"x".repeat(MAX_FIELD_CHARS));
    let numbers = [0.1, 1e300, -0.0, 9_007_199_254_740_994.0, f64::NAN];
    let first = sheet("Elements", &["Text"], texts.iter().map(|t| vec![text(t)]).collect());
    let second = sheet("Run", &["Number", "After"], numbers.iter().map(|&n| vec![Datum::Number(n), text("end")]).collect());
    let made = written(vec![first, second]);
    assert_eq!((made.cut_texts, made.renamed_sheets), (1, 0));
    assert_eq!(names_of(&made.bytes), ["Elements", "Run"]);
    let source = opened(&made.bytes);
    let elements = source.table(0, true).unwrap();
    assert_eq!(elements.headers, ["Text"]);
    assert_eq!(elements.rows.into_iter().flatten().collect::<Vec<_>>(), kept);
    let run = source.table(1, true).unwrap();
    assert_eq!(run.headers, ["Number", "After"]);
    let read: Vec<Cell> = run.rows.iter().map(|row| row[0].clone()).collect();
    assert_eq!(read, [Cell::Number(0.1), Cell::Number(1e300), Cell::Number(0.0), Cell::Number(9_007_199_254_740_994.0), Cell::Blank]);
    assert!(matches!(read[2], Cell::Number(zero) if zero.is_sign_negative()), "-0.0 keeps its sign");
    assert!(run.rows.iter().all(|row| row[1] == cell("end")));
}

#[test]
fn a_text_is_an_inline_string_and_never_a_formula() {
    let made = written(vec![sheet("S", &["=h"], vec![vec![text("=1+1")], vec![text("-2+3")]])]);
    let tree = part(&made.bytes, "/xl/worksheets/sheet1.xml");
    let data = tree.child("sheetData").unwrap();
    let cells: Vec<&El> = data.children_named("row").flat_map(|row| row.children_named("c")).collect();
    assert_eq!(cells.len(), 3);
    for c in cells {
        assert_eq!(c.attr("t"), Some("inlineStr"));
        assert!(c.child("f").is_none() && c.child("v").is_none());
    }
}

#[test]
fn a_text_with_a_blank_at_an_end_asks_for_its_blanks_to_be_kept() {
    let made = written(vec![sheet("S", &["h"], vec![vec![text(" a")], vec![text("a\t")], vec![text("a b")]])]);
    let tree = part(&made.bytes, "/xl/worksheets/sheet1.xml");
    let data = tree.child("sheetData").unwrap();
    let kept: Vec<Option<&str>> =
        data.children_named("row").skip(1).map(|row| row.child("c").unwrap().child("is").unwrap().child("t").unwrap().attr("xml:space")).collect();
    assert_eq!(kept, [Some("preserve"), Some("preserve"), None]);
}

#[test]
fn the_same_book_gives_the_same_bytes_in_parts_of_a_fixed_order_and_date() {
    let book = Book { sheets: vec![sheet("A", &["n", "t"], vec![vec![Datum::Number(1.5), text("a")]])] };
    let first = write_book(&book, CAP).unwrap().bytes;
    assert_eq!(write_book(&book, CAP).unwrap().bytes, first);
    let archive = Archive::read(&first, &diacraft_container::Limits::default()).unwrap();
    let names: Vec<&str> = archive.entries().iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "[Content_Types].xml",
            "_rels/.rels",
            "docProps/app.xml",
            "xl/workbook.xml",
            "xl/_rels/workbook.xml.rels",
            "xl/styles.xml",
            "xl/worksheets/sheet1.xml"
        ]
    );
    // Midnight of the first of January 1980, the earliest a ZIP holds.
    assert!(archive.entries().iter().all(|entry| (entry.date, entry.time) == (0x0021, 0)));
    assert_eq!(part(&first, "/docProps/app.xml").child("Application").map(El::text), Some("DiaCraft".to_owned()));
}

#[test]
fn an_empty_sheet_and_a_sheet_without_rows_are_written() {
    let empty = Sheet { name: "Empty".to_owned(), heading_row: true, columns: vec![], rows: vec![] };
    let made = written(vec![empty, sheet("Bare", &["One", "Two"], vec![])]);
    assert_eq!(names_of(&made.bytes), ["Empty", "Bare"]);
    let source = opened(&made.bytes);
    assert!(matches!(source.table(0, false), Err(Error::Empty)));
    assert_eq!(source.table(1, false).unwrap().rows, [[cell("One"), cell("Two")]]);
    let nothing = part(&made.bytes, "/xl/worksheets/sheet1.xml");
    assert!(nothing.child("sheetViews").is_none() && nothing.child("cols").is_none() && nothing.child("autoFilter").is_none());
    let heading_alone = part(&made.bytes, "/xl/worksheets/sheet2.xml");
    assert_eq!(heading_alone.child("autoFilter").and_then(|filter| filter.attr("ref")), Some("A1:B1"));
}

#[test]
fn a_short_row_is_filled_and_a_long_one_is_refused() {
    let short = sheet("S", &["a", "b", "c"], vec![vec![text("1")], vec![text("x"), text("y"), text("z")]]);
    assert_eq!(rows_of(&written(vec![short]).bytes, 0)[1], [cell("1"), Cell::Blank, Cell::Blank]);
    let refused = refusal(vec![sheet("L", &["a"], vec![vec![text("1"), text("2")]])]);
    assert!(matches!(refused, Err(Error::Invalid("a row has more values than the sheet has columns"))), "{refused:?}");
}

#[test]
fn a_book_with_no_sheet_is_refused() {
    let refused = refusal(vec![]);
    assert!(matches!(refused, Err(Error::Invalid("a workbook needs a sheet"))), "{refused:?}");
}

#[test]
fn a_sheet_with_no_heading_row_starts_at_its_first_row_and_has_no_pane_and_no_filter() {
    let mut outline = sheet("Outline", &["id", "topic"], vec![vec![text("T1"), text("12")], vec![text("T2"), text("=1+1")]]);
    outline.heading_row = false;
    let made = written(vec![outline]);
    assert_eq!(rows_of(&made.bytes, 0), [[cell("T1"), cell("12")], [cell("T2"), cell("=1+1")]]);
    let tree = part(&made.bytes, "/xl/worksheets/sheet1.xml");
    assert!(tree.child("sheetViews").is_none() && tree.child("autoFilter").is_none());
    assert!(part(&made.bytes, "/xl/workbook.xml").child("definedNames").is_none());
}

#[test]
fn sheet_names_are_mended_and_counted() {
    let long = "a".repeat(32);
    let given = [long.as_str(), "a/b", "History", "History", ""];
    let made = written(given.iter().map(|name| sheet(name, &["h"], vec![vec![text("v")]])).collect());
    assert_eq!(made.renamed_sheets, 5);
    assert_eq!(names_of(&made.bytes), ["a".repeat(31).as_str(), "a_b", "History 2", "History 3", "Sheet5"]);
}

#[test]
fn a_sheet_name_that_reads_as_an_escape_comes_back_as_given() {
    let made = written(vec![sheet("it's _x0041_", &["h"], vec![vec![text("v")]])]);
    assert_eq!(made.renamed_sheets, 0);
    assert_eq!(names_of(&made.bytes), ["it's _x0041_"]);
}

#[test]
fn the_heading_row_is_bold_stays_in_view_and_has_a_filter() {
    let rows = vec![vec![Datum::Number(1.0), text("x")], vec![Datum::Number(2.0), text("y")]];
    let made = written(vec![sheet("Year's data", &["A", "B"], rows)]);
    let tree = part(&made.bytes, "/xl/worksheets/sheet1.xml");
    let pane = tree.child("sheetViews").and_then(|views| views.child("sheetView")).and_then(|view| view.child("pane")).unwrap();
    assert_eq!((pane.attr("ySplit"), pane.attr("topLeftCell"), pane.attr("state")), (Some("1"), Some("A2"), Some("frozen")));
    assert_eq!(tree.child("autoFilter").and_then(|filter| filter.attr("ref")), Some("A1:B3"));
    let heading = tree.child("sheetData").and_then(|data| data.child("row")).unwrap();
    assert!(heading.children_named("c").all(|c| c.attr("s") == Some("1")));
    let styles = part(&made.bytes, "/xl/styles.xml");
    let bold = styles.child("cellXfs").unwrap().children_named("xf").nth(1).unwrap();
    let font: usize = bold.attr("fontId").unwrap().parse().unwrap();
    assert!(styles.child("fonts").unwrap().children_named("font").nth(font).unwrap().child("b").is_some());
    let book = part(&made.bytes, "/xl/workbook.xml");
    let name = book.child("definedNames").and_then(|names| names.child("definedName")).unwrap();
    assert_eq!((name.attr("name"), name.attr("hidden")), (Some("_xlnm._FilterDatabase"), Some("1")));
    assert_eq!(name.text(), "'Year''s data'!$A$1:$B$3");
}

#[test]
fn each_number_format_is_written_once_and_the_cells_of_a_column_name_it() {
    let formats = [
        ColumnFormat::General,
        ColumnFormat::Whole,
        ColumnFormat::Decimal { places: 0 },
        ColumnFormat::Decimal { places: 2 },
        ColumnFormat::Decimal { places: 3 },
        ColumnFormat::Percent { places: 1 },
        ColumnFormat::Percent { places: 1 },
        ColumnFormat::Text,
    ];
    let columns = formats.iter().map(|&format| column("h", format)).collect();
    let row = formats.iter().map(|_| Datum::Number(0.5)).collect();
    let made = written(vec![Sheet { name: "F".to_owned(), heading_row: true, columns, rows: vec![row] }]);
    let styles = part(&made.bytes, "/xl/styles.xml");
    let numbers = styles.child("numFmts").unwrap();
    let codes: Vec<_> = numbers.children_named("numFmt").map(|n| (n.attr("numFmtId").unwrap(), n.attr("formatCode").unwrap())).collect();
    assert_eq!(codes, [("164", "0.000"), ("165", "0.0%")]);
    let ids: Vec<_> = styles.child("cellXfs").unwrap().children_named("xf").map(|xf| xf.attr("numFmtId").unwrap()).collect();
    assert_eq!(ids, ["0", "0", "1", "2", "164", "165", "49"]);
    let tree = part(&made.bytes, "/xl/worksheets/sheet1.xml");
    let data_row = tree.child("sheetData").unwrap().children_named("row").nth(1).unwrap();
    let used: Vec<Option<&str>> = data_row.children_named("c").map(|c| c.attr("s")).collect();
    assert_eq!(used, [None, Some("2"), Some("2"), Some("3"), Some("4"), Some("5"), Some("5"), Some("6")]);
}

#[test]
fn a_column_is_as_wide_as_asked_or_as_its_longest_text_of_the_first_two_hundred_rows() {
    let mut rows = vec![vec![text("ab"), Datum::Empty, text(&"y".repeat(100)), text("two\nlines of which this is the longest")]];
    rows.extend((0..200).map(|_| vec![]));
    rows.push(vec![text(&"z".repeat(40))]);
    let mut widths_of = sheet("W", &["h", "h", "h", "h", "h", "h"], rows);
    widths_of.columns[1].width = Width::Characters(20);
    widths_of.columns[4].width = Width::Characters(0);
    widths_of.columns[5].width = Width::Characters(1_000);
    let tree = part(&written(vec![widths_of]).bytes, "/xl/worksheets/sheet1.xml");
    let widths: Vec<_> = tree.child("cols").unwrap().children_named("col").map(|col| col.attr("width").unwrap()).collect();
    assert_eq!(widths, ["8", "20", "60", "34", "1", "255"]);
}

#[test]
fn a_workbook_holds_64_sheets_and_refuses_65() {
    let sheets = |count: usize| (0..count).map(|n| sheet(&format!("s{n}"), &["h"], vec![])).collect::<Vec<_>>();
    assert_eq!(names_of(&written(sheets(MAX_SHEETS)).bytes).len(), 64);
    let refused = refusal(sheets(MAX_SHEETS + 1));
    assert!(matches!(refused, Err(Error::Limit("sheets"))), "{refused:?}");
}

#[test]
fn a_sheet_holds_256_columns_and_refuses_257() {
    let wide = |columns: usize| sheet("W", &vec!["h"; columns], vec![]);
    assert_eq!(rows_of(&written(vec![wide(MAX_COLUMNS)]).bytes, 0)[0].len(), 256);
    let refused = refusal(vec![wide(MAX_COLUMNS + 1)]);
    assert!(matches!(refused, Err(Error::Limit("columns"))), "{refused:?}");
}

#[test]
fn a_sheet_holds_1048576_rows_with_its_heading_and_refuses_one_more() {
    for heading_row in [true, false] {
        let most = MAX_BOOK_ROWS - usize::from(heading_row);
        let tall = |rows: usize| {
            let mut tall = sheet("T", &["h"], vec![Vec::new(); rows]);
            tall.heading_row = heading_row;
            tall
        };
        assert!(refusal(vec![tall(most)]).is_ok(), "{most} rows, heading row {heading_row}");
        let refused = refusal(vec![tall(most + 1)]);
        assert!(matches!(refused, Err(Error::Limit("rows"))), "{refused:?}");
    }
}

#[test]
fn a_workbook_holds_4000000_cells_over_its_sheets_and_refuses_more() {
    let block = |name: &str, rows: usize| sheet(name, &vec!["h"; MAX_COLUMNS], vec![Vec::new(); rows]);
    // 256 columns of 15,625 rows, the heading row among them, are 4,000,000 cells.
    assert!(refusal(vec![block("A", 15_624)]).is_ok());
    let refused = refusal(vec![block("A", 15_625)]);
    assert!(matches!(refused, Err(Error::Limit("cells"))), "{refused:?}");
    let over = refusal(vec![block("A", 7_812), block("B", 7_812)]);
    assert!(matches!(over, Err(Error::Limit("cells"))), "{over:?}");
}

#[test]
fn a_file_of_the_cap_is_written_and_one_byte_less_is_refused() {
    let book = Book { sheets: vec![sheet("C", &["a"], (0..100).map(|n| vec![Datum::Number(f64::from(n))]).collect())] };
    let whole = write_book(&book, CAP).unwrap().bytes;
    assert_eq!(rows_of(&whole, 0).len(), 101);
    let length = whole.len();
    assert_eq!(write_book(&book, length).unwrap().bytes.len(), length);
    for cap in [length - 1, 64, 0] {
        let refused = write_book(&book, cap);
        assert!(matches!(refused, Err(Error::Limit("file bytes"))), "cap {cap}: {refused:?}");
    }
}

/// Any text of a few pieces: any character, and the sequences that a writer of XML or of a workbook's strings has to spell with care.
fn any_text() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        any::<char>().prop_map(String::from),
        Just("_x".to_owned()),
        Just("_x000D_".to_owned()),
        Just("_x005F_".to_owned()),
        Just("_".to_owned()),
        Just("<&>\"'".to_owned()),
        Just("]]>".to_owned()),
        Just(" ".to_owned()),
        Just("\r\n".to_owned()),
        Just("\t".to_owned()),
    ];
    proptest::collection::vec(piece, 0..8).prop_map(|pieces| pieces.concat())
}

/// Any value of a cell, numbers of every bit pattern among them.
fn any_datum() -> impl Strategy<Value = Datum> {
    prop_oneof![
        Just(Datum::Empty),
        any_text().prop_map(Datum::Text),
        any::<f64>().prop_map(Datum::Number),
        any::<u64>().prop_map(|bits| Datum::Number(f64::from_bits(bits))),
    ]
}

/// What the reader gives for a value: the characters XML does not allow are left out, and a number that is not finite is blank.
fn read_as(value: &Datum) -> Cell {
    match value {
        Datum::Empty => Cell::Blank,
        Datum::Text(text) => cell(&text.chars().filter(|&c| xml_char(c)).collect::<String>()),
        Datum::Number(number) if number.is_finite() => Cell::Number(*number),
        Datum::Number(_) => Cell::Blank,
    }
}

/// Every part of the package, the content types among them, is well-formed XML.
fn parts_are_well_formed(bytes: &[u8]) -> Result<(), TestCaseError> {
    let package = Package::read(bytes, &Limits::default()).map_err(|e| TestCaseError::fail(e.to_string()))?;
    prop_assert!(parse(package.content_types_bytes()).is_ok());
    for name in package.parts() {
        prop_assert!(package.part(name).is_some_and(|part| parse(part).is_ok()), "{}", name);
    }
    Ok(())
}

/// The rows the reader gives for a sheet with these headings and rows.
fn read_back(headings: &[String], rows: &[Vec<Datum>]) -> Vec<Vec<Cell>> {
    let mut expected: Vec<Vec<Cell>> = vec![headings.iter().map(|h| read_as(&Datum::Text(h.clone()))).collect()];
    for row in rows {
        let mut cells: Vec<Cell> = row.iter().map(read_as).collect();
        cells.resize(headings.len(), Cell::Blank);
        expected.push(cells);
    }
    // A row with nothing in it is not written, so the last ones are not read.
    while expected.last().is_some_and(|row| row.iter().all(|c| *c == Cell::Blank)) {
        expected.pop();
    }
    expected
}

fn a_sheet_reads_back(name: String, headings: &[String], rows: Vec<Vec<Datum>>) -> Result<(), TestCaseError> {
    let columns = headings.iter().map(|h| column(h, ColumnFormat::General)).collect();
    let book = Book { sheets: vec![Sheet { name, heading_row: true, columns, rows: rows.clone() }] };
    let made = write_book(&book, CAP).map_err(|e| TestCaseError::fail(e.to_string()))?;
    parts_are_well_formed(&made.bytes)?;
    let source = Source::open(Format::Xlsx, &made.bytes).map_err(|e| TestCaseError::fail(e.to_string()))?;
    let name = source.choices().first().map(|choice| choice.name.clone()).unwrap_or_default();
    prop_assert!((1..=31).contains(&name.encode_utf16().count()), "{:?}", name);
    prop_assert!(!name.contains([':', '\\', '/', '?', '*', '[', ']']) && !name.starts_with('\'') && !name.ends_with('\''), "{:?}", name);
    let read = source.table(0, false).map_err(|e| TestCaseError::fail(e.to_string()))?;
    prop_assert_eq!(read.rows, read_back(headings, &rows));
    Ok(())
}

#[test]
fn any_texts_and_numbers_give_well_formed_parts_and_read_back() {
    let config = ProptestConfig { cases: 200, failure_persistence: None, ..ProptestConfig::default() };
    let mut runner = TestRunner::new_with_rng(config, TestRng::deterministic_rng(RngAlgorithm::ChaCha));
    let rows = proptest::collection::vec(proptest::collection::vec(any_datum(), 0..4), 0..6);
    let strategy = (any_text(), proptest::collection::vec(any_text(), 1..4), rows);
    runner
        .run(&strategy, |(name, headings, mut rows)| {
            rows.iter_mut().for_each(|row| row.truncate(headings.len()));
            a_sheet_reads_back(name, &headings, rows)
        })
        .unwrap();
}

#[test]
#[ignore = "writes a workbook into the folder named by BOOK_WRITE_DIR, for a person to open in a spreadsheet program"]
fn write_a_workbook_to_open() {
    let folder = std::env::var("BOOK_WRITE_DIR").expect("BOOK_WRITE_DIR names a folder");
    let columns = vec![
        column("Element", ColumnFormat::Text),
        column("Tokens", ColumnFormat::Whole),
        column("Average time (min)", ColumnFormat::Decimal { places: 3 }),
        column("Total cost (USD)", ColumnFormat::Decimal { places: 2 }),
        column("Utilisation", ColumnFormat::Percent { places: 1 }),
    ];
    let rows = (1..=200)
        .map(|n| {
            let n = f64::from(n);
            let name = text(&format!("Task {n}"));
            vec![name, Datum::Number(n), Datum::Number(n / 7.0), Datum::Number(n * 12.5), Datum::Number(n / 400.0)]
        })
        .collect();
    let elements = Sheet { name: "Elements".to_owned(), heading_row: true, columns, rows };
    let odd = ["=1+1", "@x", "  blanks  ", "two\nlines", "<&>\"", "_x000D_", "\u{1f389}"];
    let texts = sheet("Texts", &["As typed"], odd.iter().map(|t| vec![text(t)]).collect());
    let made = written(vec![elements, texts]);
    std::fs::write(std::path::Path::new(&folder).join("book.xlsx"), made.bytes).unwrap();
}
