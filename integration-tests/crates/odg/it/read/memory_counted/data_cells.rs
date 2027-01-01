//! Shapes with cells in DiaCraft's data. The data is read into a map of its own, whose cells go to the shape: a shape pays for the map that it holds, and not for the one that is gone.

use diacraft_odg::{Limits, read_partial};

use super::{attr_value, many, size};
use crate::support::drawing::Drawing;

/// Cells that the markup of a rectangle says too.
const OF_THE_MARKUP: [&str; 6] = ["FillPattern", "FillForegnd", "LinePattern", "LineWeight", "LineColor", "Rounding"];

/// The items that the first leaf of a map of cells is charged: 1,344 bytes.
const LEAF: u64 = 1_344 / 64;

/// `n` rectangles, each on a style of its own whose data says the cells `names`.
fn rectangles(n: usize, names: &[String]) -> Drawing {
    let cells = |k: usize| names.iter().map(|name| format!("<Cell N=\"{name}\" V=\"0.{k}\" U=\"IN\"/>")).collect::<String>();
    Drawing::a4()
        .auto(&many(n, |k| {
            format!(
                r##"<style:style style:name="gr{k}" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#112233" draw:stroke="solid" svg:stroke-width="1mm" svg:stroke-color="#445566" diacraft:version="1" diacraft:cells="{}"/></style:style>"##,
                attr_value(&format!("<Sheet>{}</Sheet>", cells(k)))
            )
        }))
        .page(&many(n, |k| format!(r#"<draw:rect draw:style-name="gr{k}" {}/>"#, size(k))))
}

/// The data of each says cells that its markup does too.
pub(super) fn of_the_markup(n: usize) -> Drawing {
    rectangles(n, &OF_THE_MARKUP.map(str::to_owned))
}

/// The data of each says `count` cells that its markup does not.
pub(super) fn new_ones(n: usize, count: usize) -> Drawing {
    rectangles(n, &(0..count).map(|at| format!("User{at:02}")).collect::<Vec<_>>())
}

/// The items that a read spends on a rectangle whose data says the cells `names`.
fn items(names: &[&str]) -> u64 {
    let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    let of = |n: usize| {
        let (read, report) = read_partial(&rectangles(n, &names).bytes(), &Limits::default());
        assert!(read.is_ok());
        report.index.read_cost().items
    };
    (of(120) - of(20)) / 100
}

#[test]
fn a_cell_that_takes_the_place_of_the_markups_is_charged_no_map() {
    let more = items(&["LineWeight"]) - items(&[]);
    assert!(more < LEAF, "{more} items for one cell");
}

/// The map is held until its cells are on the shape: the read has room for it or is refused, and what a save sets aside for a read has it too. The text of the data pays for a part of it, and stays paid.
#[test]
fn the_map_of_the_data_is_counted_while_it_is_held() {
    let (_, report) = rectangles(1, &["LineWeight".to_owned()]).read();
    let cost = report.index.read_cost();
    assert!(cost.most_items_given_back >= LEAF / 2, "{cost:?}");
}
