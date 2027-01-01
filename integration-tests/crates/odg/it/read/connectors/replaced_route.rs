//! **A connector whose rows are in DiaCraft's data has a route in its markup too, which is read, judged and let go of**: what it was charged is given back with it. Where the route of the markup
//! stands, it is charged as any other.

use diacraft_odg::{Limits, ReadReport, read_partial};

use crate::support::drawing::{Drawing, num, row_cell, rows, shape};

/// The items of a row of a route, with its two cells.
const ROW: u64 = 21 + 2 * 4;

/// The far end of the connectors here, 4 cm from the near one.
const END: f64 = 4.0 / 2.54;

/// The route of the markup through `legs` legs, from (1 cm, 1 cm) to (5 cm, 1 cm).
fn route(legs: usize) -> String {
    let bends: String = (1..legs).map(|k| format!(" L{} {}", 1000 + k % 4000, 1000 + 500 * (k % 2))).collect();
    format!("M1000 1000{bends} L5000 1000")
}

/// `n` connectors with the markup's route through `legs` legs, whose data says a route with one bend that ends `end` inches along.
pub(crate) fn with_rows(n: usize, legs: usize, end: f64) -> Drawing {
    let point = |ix: usize, kind: &str, x: f64, y: f64| format!("<Row IX='{ix}' T='{kind}'><Cell N='X' V='{x}'/><Cell N='Y' V='{y}'/></Row>");
    let auto = (0..n).map(|k| {
        let rows = [point(1, "MoveTo", 0.0, 0.0), point(2, "LineTo", 0.5, 0.25 + k as f64), point(3, "LineTo", end, 0.0)].concat();
        let data = format!("<Sheet><Section N='Geometry' IX='0'><Cell N='NoFill' V='1'/>{rows}</Section></Sheet>").replace('<', "&lt;").replace('>', "&gt;");
        format!(
            r#"<style:style style:name="gr{k}" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:s-Geometry-0="{data}"/></style:style>"#
        )
    });
    let page = (0..n).map(|k| {
        format!(
            r#"<draw:connector draw:style-name="gr{k}" draw:type="standard" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm" svg:viewBox="0 0 4001 501" svg:d="{}"/>"#,
            route(legs)
        )
    });
    Drawing::a4().auto(&auto.collect::<String>()).page(&page.collect::<String>())
}

/// The connectors keep the rows of their data.
#[cfg(target_os = "linux")]
pub(crate) fn with_rows_that_stand(n: usize) -> Drawing {
    with_rows(n, 6, END)
}

/// The rows of the data end elsewhere than the connector: those of the markup's route stand.
#[cfg(target_os = "linux")]
pub(crate) fn with_rows_of_an_old_end(n: usize) -> Drawing {
    with_rows(n, 6, END - 0.5)
}

fn read_with(drawing: &Drawing, limits: &Limits) -> (bool, ReadReport) {
    let (read, report) = read_partial(&drawing.bytes(), limits);
    (read.is_ok(), report)
}

fn items(drawing: &Drawing) -> u64 {
    let (whole, report) = read_with(drawing, &Limits::default());
    assert!(whole);
    report.work.items
}

/// A look at each row, and at the text of the path, is work that stays spent: some two items a row, where a row that is kept costs 29.
#[test]
fn a_route_that_the_data_takes_the_place_of_costs_no_row() {
    let more = items(&with_rows(1, 400, END)) - items(&with_rows(1, 2, END));
    assert!(more < 398 * 4, "{more} items for 398 legs more");
    let (doc, _) = with_rows(1, 400, END).read();
    let connector = shape(&doc, 0, 0);
    assert_eq!(rows(connector, 0), 3, "the rows of the data");
    assert_eq!(num(row_cell(connector, "Geometry", Some(0), 2, "Y")), 0.25);
}

#[test]
fn a_route_that_stands_in_place_of_the_data_is_charged() {
    let (few, many) = (with_rows(1, 2, END - 0.5), with_rows(1, 400, END - 0.5));
    assert_eq!(rows(shape(&many.read().0, 0, 0), 0), 401, "the rows of the markup");
    let more = items(&many) - items(&few);
    assert!(more >= 398 * ROW, "{more} items for 398 rows more");
}

/// The route is held while it is judged: the read has room for it or is refused, and what a save sets aside for a read has it too.
#[test]
fn a_route_is_counted_while_it_is_held() {
    let (few, many) = (with_rows(1, 2, END), with_rows(1, 400, END));
    let of = |drawing: &Drawing| *read_with(drawing, &Limits::default()).1.index.read_cost();
    let more = of(&many).transient_bytes() - of(&few).transient_bytes();
    assert!(more >= 398 * ROW * 64, "{more} bytes more while it reads");
    let tight = Limits { max_items: usize::try_from(items(&many) + 100).unwrap(), ..Limits::default() };
    assert!(!read_with(&many, &tight).0, "there is no room for the route");
}
