//! Any sheets go into the workbook writer: a book is refused or gives a package whose parts are well-formed XML and that the crate's own reader opens.

#![no_main]

use diacraft_data::{Book, Column, ColumnFormat, Datum, Error, Format, Sheet, Source, Width, write_book};
use diacraft_opc::{Limits, Package, xml};
use libfuzzer_sys::fuzz_target;

/// The most sheets that one input makes, and the most columns and rows of each.
const SHEETS: usize = 4;
const COLUMNS: usize = 8;
const ROWS: usize = 32;

/// A sheet's name, whether it has a heading row, its columns (heading, format and width) and its rows of values (kind, text and bits).
type Given = (String, bool, Vec<(String, u8, u16)>, Vec<Vec<(u8, String, u64)>>);

fuzz_target!(|input: Vec<Given>| {
    let book = Book { sheets: input.into_iter().take(SHEETS).map(sheet).collect() };
    let Ok(written) = write_book(&book, 1 << 22) else { return };
    let package = Package::read(&written.bytes, &Limits::default());
    let Ok(package) = package else { panic!("the writer's own package does not read: {:?}", package.err()) };
    for name in package.parts() {
        assert!(package.part(name).is_some_and(|part| xml::parse(part).is_ok()), "{name} is not well-formed");
    }
    match Source::open(Format::Xlsx, &written.bytes) {
        Ok(source) => {
            assert_eq!(source.choices().len(), book.sheets.len(), "sheets");
            for at in 0..book.sheets.len() {
                let table = source.table(at, false);
                assert!(matches!(table, Ok(_) | Err(Error::Empty | Error::Limit(_))), "{:?}", table.err());
            }
        }
        // The reader has tighter caps than the writer.
        Err(Error::Limit(_)) => {}
        Err(error) => panic!("the writer's own file does not open: {error}"),
    }
});

fn sheet((name, heading_row, columns, rows): Given) -> Sheet {
    let columns: Vec<Column> = columns.into_iter().take(COLUMNS).map(column).collect();
    let width = columns.len();
    let rows = rows.into_iter().take(ROWS).map(|row| row.into_iter().take(width).map(datum).collect()).collect();
    Sheet { name, heading_row, columns, rows }
}

fn column((heading, format, width): (String, u8, u16)) -> Column {
    let places = format / 8;
    let format = match format % 5 {
        0 => ColumnFormat::General,
        1 => ColumnFormat::Whole,
        2 => ColumnFormat::Decimal { places },
        3 => ColumnFormat::Percent { places },
        _ => ColumnFormat::Text,
    };
    let width = if width % 2 == 0 { Width::FromTexts } else { Width::Characters(width) };
    Column { heading, width, format }
}

fn datum((kind, text, bits): (u8, String, u64)) -> Datum {
    match kind % 3 {
        0 => Datum::Empty,
        1 => Datum::Text(text),
        _ => Datum::Number(f64::from_bits(bits)),
    }
}
