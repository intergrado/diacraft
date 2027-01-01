//! What a caller may give back for a row that it lets go of is no more than the reader charged for it.

use diacraft_sheetxml::price::row_at_least;
use diacraft_sheetxml::{Cx, Scope, SheetReader, Warnings};

use crate::{BIG, Main, parse};

/// Rows of a few cells and of many, with and without names, units, formulas and text.
fn rows() -> Vec<String> {
    let many = |n: usize, value: &str| {
        (0..n).fold(String::from(r#"<Row N="Many">"#), |row, at| row + &format!(r#"<Cell N="Cell{at}" V="{value}"/>"#)) + "</Row>"
    };
    let long = "Sheet of ".repeat(40);
    let given = [
        r#"<Row N="A"/>"#,
        r#"<Row IX="3" T="LineTo"><Cell N="X" V="0.5" U="IN"/><Cell N="Y" V="0.25"/></Row>"#,
        r#"<Row N="Kind"><Cell N="Value" V="Order" U="STR"/><Cell N="Prompt" V=""/></Row>"#,
        r#"<Row N="Said"><Cell N="Value" F="MAX(Width*0.5,Height*0.5)" V="1"/></Row>"#,
        r#"<Row N="Words"><Cell N="Value">held as text</Cell></Row>"#,
        r#"<Row N="Kept" Other="x"><Cell N="Value" V="1" Other="y"/><Else/></Row>"#,
    ];
    let mut rows = given.map(str::to_owned).to_vec();
    rows.extend([many(1, "1"), many(11, ""), many(12, "0.125"), many(60, "1"), many(12, &long)]);
    rows
}

#[test]
fn the_price_of_a_row_is_no_more_than_the_row_was_charged() {
    let section = |rows: &str| format!(r#"<Sheet><Section N="User"><Row N="First"/>{rows}</Section></Sheet>"#);
    for row in rows() {
        // The reader has met every word and every formula of the row before: it pays for none of them again.
        let mut reader = SheetReader::new(BIG).with_known_formulas();
        let mut warnings = Warnings::new(0);
        let mut read = |rows: &str| {
            let before = reader.stats().bytes;
            let el = parse(&section(rows));
            let sheet = reader.read_sheet_only(&mut Cx::new(&mut warnings, "a test"), &el, &Scope::<Main>::empty().enter(&el)).unwrap();
            (sheet, reader.stats().bytes - before)
        };
        read(&row);
        let ((sheet, with), (_, without)) = (read(&row), read(""));
        let held = sheet.sections[0].rows.get(1).unwrap();
        let (price, charged) = (row_at_least(held), with - without);
        assert!(price > 0 && price <= charged, "{price} bytes given back of {charged} for {row}");
        assert!(price * 4 >= charged * 3 || row.contains("Else"), "{price} bytes given back of {charged} for {row}");
    }
}
