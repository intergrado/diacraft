//! The drain, waste and vent parts, through the commands a person and a program use.

mod figures;
mod menus;
mod plan_views;

use diacraft_doc::{CellAddr, Owner, SheetRef, TextPart};
use serde_json::{Value, json};

use super::sizes;
use crate::Session;
use crate::draw::Reader;
use crate::stencil::Units;

const MM: f64 = 25.4;

/// The tolerance of the test vectors: half a thousandth of an inch.
const NEAR: f64 = 0.0005;

/// The parts in the order of the stencil: id, name, first and last place of the size list, the place it starts at.
const PARTS: [(&str, &str, usize, usize, usize); 20] = [
    ("pipe", "Pipe", 0, 6, 3),
    ("quarter-bend", "1/4 Bend", 0, 6, 3),
    ("long-sweep-quarter-bend", "Long-Sweep 1/4 Bend", 1, 5, 3),
    ("vent-quarter-bend", "Vent 1/4 Bend", 1, 3, 2),
    ("sixth-bend", "1/6 Bend", 1, 4, 3),
    ("eighth-bend", "1/8 Bend", 0, 6, 3),
    ("sixteenth-bend", "1/16 Bend", 1, 6, 3),
    ("sanitary-tee", "Sanitary Tee", 0, 6, 3),
    ("double-sanitary-tee", "Double Sanitary Tee", 1, 4, 3),
    ("vent-tee", "Vent Tee", 1, 4, 2),
    ("test-tee", "Test Tee", 1, 6, 3),
    ("wye", "Wye", 0, 6, 3),
    ("double-wye", "Double Wye", 1, 5, 3),
    ("combination-wye-eighth-bend", "Combination Wye and 1/8 Bend", 1, 6, 3),
    ("coupling", "Coupling", 0, 6, 3),
    ("reducer", "Reducer", 1, 6, 3),
    ("cleanout", "Cleanout", 0, 6, 3),
    ("cap", "Cap", 0, 6, 3),
    ("p-trap", "P-Trap", 1, 4, 1),
    ("closet-flange", "Closet Flange", 3, 4, 3),
];

/// The place of the first and the last size of the small end of a reducer, and the one it starts at.
const SMALL: (usize, usize, usize) = (0, 5, 2);

const US: [&str; 7] = ["1-1/4 in", "1-1/2 in", "2 in", "3 in", "4 in", "6 in", "8 in"];
const METRIC: [&str; 7] = ["DN 32", "DN 40", "DN 50", "DN 80", "DN 100", "DN 150", "DN 200"];

/// The table of sizes as the specification prints it, with 0 for a size a row does not have.
const PRINTED: [(&str, [f64; 7]); 24] = [
    ("D", [1.66, 1.9, 2.375, 3.5, 4.5, 6.625, 8.625]),
    ("W", [0.14, 0.145, 0.154, 0.216, 0.237, 0.28, 0.322]),
    ("S", [0.75, 0.71875, 0.7578125, 1.5, 1.75, 3.0, 4.0]),
    ("A90", [1.5625, 1.75, 2.3125, 3.0625, 3.875, 5.0, 6.0]),
    ("ALS", [0.0, 2.75, 3.25, 4.0625, 4.9375, 9.0, 0.0]),
    ("AV", [0.0, 1.1875, 1.5, 1.875, 2.5, 0.0, 0.0]),
    ("A60", [0.0, 1.0, 1.3125, 1.6875, 2.0625, 0.0, 0.0]),
    ("A45", [1.0, 1.125, 1.5, 1.75, 2.1875, 2.0625, 2.0625]),
    ("A22", [0.0, 0.5, 0.6875, 0.8125, 1.0, 1.5, 1.5]),
    ("BST", [2.3125, 2.75, 3.6875, 4.875, 6.125, 8.5, 10.5]),
    ("ATT", [0.0, 1.9375, 2.25, 2.6875, 3.375, 4.0, 5.25]),
    ("BTT", [0.0, 2.375, 3.0, 3.875, 5.125, 8.0, 10.5]),
    ("AWY", [3.625, 4.0, 5.0, 6.625, 8.25, 10.1875, 14.125]),
    ("BWY", [1.0625, 1.125, 1.375, 1.625, 1.875, 1.75, 2.375]),
    ("CWY", [2.5625, 2.875, 3.625, 5.0, 6.375, 8.4375, 11.75]),
    ("ACO", [0.0, 3.9375, 5.125, 7.5625, 10.0, 11.46875, 14.59375]),
    ("BCO", [0.0, 3.5, 4.4375, 6.5, 8.5, 10.125, 14.125]),
    ("CCO", [0.0, 3.9375, 5.125, 7.5625, 10.0, 11.140625, 14.71875]),
    ("BCP", [1.625, 1.5625, 1.75, 3.1875, 3.75, 6.25, 8.25]),
    ("LCL", [0.9375, 0.90625, 1.03125, 1.65625, 1.125, 1.375, 1.875]),
    ("PLG", [0.75, 0.75, 0.75, 1.0, 1.0, 1.0, 1.0]),
    ("RTR", [0.0, 1.75, 2.5, 3.375, 4.25, 0.0, 0.0]),
    ("ATR", [0.0, 4.625, 6.59375, 8.9375, 11.203125, 0.0, 0.0]),
    ("BTR", [0.0, 3.859375, 4.75, 6.84375, 8.1875, 0.0, 0.0]),
];

/// Whether the part `kind` has a branch and so a size of its own for it: a tee or a wye. The test tee has none, and the sixteenth bend's name only holds the letters of one.
fn branched(kind: &str) -> bool {
    kind != "test-tee" && kind.split('-').any(|word| matches!(word, "tee" | "wye"))
}

/// The views of a part from above or from an end, beside the side view, as the menu names them.
fn views_of(kind: &str) -> &'static [&'static str] {
    match kind {
        "quarter-bend" | "long-sweep-quarter-bend" | "vent-quarter-bend" => &["Inlet Toward You", "Inlet Away From You"],
        "sanitary-tee" | "double-sanitary-tee" | "vent-tee" | "test-tee" | "combination-wye-eighth-bend" | "p-trap" | "closet-flange" => {
            &["From Above"]
        }
        "cleanout" => &["From the End"],
        _ => &[],
    }
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().next().unwrap().id
}

/// A session on a blank drawing of `units` whose page is at 1 to `scale`.
fn plan(units: &str, scale: f64) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({ "units": units }));
    let page = page(&s);
    run(&mut s, "page.scale", json!({"page": page, "paper": 1.0, "drawing": scale}));
    s
}

/// A US drawing at 1 inch to 1 foot, the scale of the US masters.
fn us() -> Session {
    plan("us", 12.0)
}

/// Drops the part `kind` with its pin at (`x`, `y`) in drawing inches of a page at 1 inch to 1 foot.
fn drop_at(s: &mut Session, kind: &str, x: f64, y: f64) -> u32 {
    let page = page(s);
    let answer = run(s, "shape.drop", json!({"master": format!("dwv-fittings.{kind}"), "page": page, "x": x / 12.0, "y": y / 12.0}));
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{answer}"))).unwrap()
}

fn drop_part(s: &mut Session, kind: &str) -> u32 {
    drop_at(s, kind, 60.0, 48.0)
}

/// Chooses an item of a Shape Data row.
fn choose(s: &mut Session, id: u32, row: &str, value: &str) {
    let page = page(s);
    run(s, "shapedata.set", json!({"id": id, "page": page, "row": row, "value": value}));
}

/// Writes a cell as a file may hold it, past what the Shape Data window takes.
fn write(s: &mut Session, id: u32, cell: &str, formula: &str) {
    let page = page(s);
    run(s, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": formula}));
}

/// The number of a cell, a length in inches and an angle in radians whatever unit it shows.
fn number(s: &Session, id: u32, addr: &CellAddr) -> f64 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page(s)), id).unwrap();
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at);
    assert!(reader.is_set(&sheet, addr), "shape {id} has no {addr:?}");
    reader.addr_number(&sheet, addr)
}

fn cell(s: &Session, id: u32, name: &str) -> f64 {
    number(s, id, &CellAddr::direct(name))
}

fn user(s: &Session, id: u32, row: &str) -> f64 {
    number(s, id, &crate::schedule::parts::user(row))
}

/// The text of a cell.
fn text(s: &mut Session, id: u32, name: &str) -> String {
    let page = page(s);
    let answer = run(s, "sheet.cell", json!({"id": id, "page": page, "cell": name}));
    answer["value"].as_str().map_or_else(|| answer["value"].to_string(), str::to_owned)
}

/// The words the shape shows: its own text's, else its master's fields as its rows work them out.
fn words(s: &Session, id: u32) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page(s)), id).unwrap();
    let parts = crate::draw::shown_parts(doc, &at);
    let said = parts.iter().filter_map(|part| match part {
        TextPart::Chars(chars) => Some(chars.to_string()),
        TextPart::Fld { text, .. } => Some(text.to_string()),
        _ => None,
    });
    said.collect()
}

#[track_caller]
fn near(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < NEAR, "{what}: {got}, expected {want}");
}

/// The ends of the shape on the page: each place, less the place of `J`, with its direction.
fn ends(s: &Session, id: u32) -> Vec<[f64; 4]> {
    let doc = s.document().unwrap();
    let corner = (cell(s, id, "PinX") - cell(s, id, "LocPinX"), cell(s, id, "PinY") - cell(s, id, "LocPinY"));
    let j = (corner.0 + user(s, id, "JX"), corner.1 + user(s, id, "JY"));
    crate::draw::connection_points(doc, page(s), id).iter().map(|p| [p.x - j.0, p.y - j.1, p.dir_x, p.dir_y]).collect()
}

#[track_caller]
fn assert_ends(got: &[[f64; 4]], want: &[[f64; 4]], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?}");
    for (at, (got, want)) in got.iter().zip(want).enumerate() {
        for (name, got, want) in [("x", got[0], want[0]), ("y", got[1], want[1]), ("DirX", got[2], want[2]), ("DirY", got[3], want[3])] {
            near(got, want, &format!("{what}, end {}: {name}", at + 1));
        }
    }
}

// ---- the dimensions ------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_table_holds_the_numbers_of_the_specification() {
    assert_eq!(sizes::TABLE.len(), PRINTED.len());
    for ((name, held), (printed, numbers)) in sizes::TABLE.iter().zip(PRINTED) {
        assert_eq!((*name, *held), (printed, numbers));
        for (at, inches) in numbers.iter().enumerate() {
            assert_eq!(sizes::inches(name, at), *inches, "{name} at {at}");
        }
    }
    assert_eq!(sizes::inches("D", 7), 0.0, "no size past the list");
    assert_eq!(sizes::read("AV", "N"), "INDEX(User.N,\"0 in;1.1875 in;1.5 in;1.875 in;2.5 in;0 in;0 in\")*User.K");
}

/// For a US and a metric master, as dropped and as listed.
#[test]
fn each_part_drops_at_its_default_size() {
    let wanted = [
        (24.0, 3.5),
        (6.53, 6.53),
        (7.53, 7.53),
        (3.6, 3.6),
        (6.48, 5.71),
        (6.94, 5.65),
        (5.2, 4.67),
        (6.53, 7.88),
        (9.13, 7.88),
        (3.6, 4.52),
        (5.65, 6.88),
        (7.95, 9.63),
        (11.97, 9.63),
        (11.03, 11.03),
        (3.19, 3.93),
        (3.07, 3.93),
        (3.93, 2.66),
        (3.93, 1.72),
        (6.44, 5.9),
        (7.0, 2.75),
    ];
    for (units, scale) in [("us", 12.0), ("metric", 20.0)] {
        for ((kind, ..), want) in PARTS.iter().zip(wanted) {
            let mut s = plan(units, scale);
            let page = page(&s);
            let answer = run(&mut s, "shape.drop", json!({"master": format!("dwv-fittings.{kind}"), "page": page, "x": 4.0, "y": 4.0}));
            let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
            let want = if units == "metric" && *kind == "pipe" { (600.0 / MM, want.1) } else { want };
            let got = (cell(&s, id, "Width"), cell(&s, id, "Height"));
            // The specification gives the sizes to a hundredth.
            assert!((got.0 - want.0).abs() < 0.0051 && (got.1 - want.1).abs() < 0.0051, "{units} {kind}: {got:?}, expected {want:?}");
            // What the listing says is what the drop makes, to the last places of a number.
            let spec = crate::stencil::find_any(&format!("dwv-fittings.{kind}")).unwrap();
            let listed = spec.size_in(if units == "metric" { Units::Metric } else { Units::Us });
            assert!((got.0 - listed.0).abs() < 1e-9 && (got.1 - listed.1).abs() < 1e-9, "{units} {kind}: {got:?} listed as {listed:?}");
        }
    }
    let mut s = us();
    let (bend, wye) = (drop_part(&mut s, "quarter-bend"), drop_part(&mut s, "wye"));
    near(cell(&s, bend, "Width"), 6.5285, "1/4 Bend, across");
    near(cell(&s, bend, "Height"), 6.5285, "1/4 Bend, up");
    near(cell(&s, wye, "Width"), 7.9524, "Wye, across");
    near(cell(&s, wye, "Height"), 9.625, "Wye, up");
    let trap = drop_part(&mut s, "p-trap");
    near(cell(&s, trap, "Width"), 6.4387, "P-Trap, across");
    near(cell(&s, trap, "Height"), 5.9044, "P-Trap, up");
}

#[test]
fn the_hubs_are_as_wide_as_the_pipe_and_two_walls_and_a_vent_bend_keeps_two_apart() {
    let mut s = us();
    let id = drop_part(&mut s, "quarter-bend");
    for (size, want) in US.iter().zip([1.94, 2.19, 2.683, 3.932, 4.974, 7.185, 9.269]) {
        choose(&mut s, id, "Size", size);
        near(user(&s, id, "H"), want, size);
    }
    let vent = drop_part(&mut s, "vent-quarter-bend");
    choose(&mut s, vent, "Size", "3 in");
    near(user(&s, vent, "H"), 3.67, "the hub of a 3 in Vent 1/4 Bend");
}

#[test]
fn a_smaller_branch_widens_the_run_of_the_fitting_of_its_size() {
    let mut s = us();
    let tee = drop_part(&mut s, "sanitary-tee");
    choose(&mut s, tee, "Branch", "2 in");
    near(cell(&s, tee, "Width"), 5.5988, "the tee, across");
    near(cell(&s, tee, "Height"), 6.6875, "the tee, up");
    assert_ends(&ends(&s, tee), &[[0.0, -3.8125, 0.0, -1.0], [0.0, 2.875, 0.0, 1.0], [3.6328, 0.0, 1.0, 0.0]], "Sanitary Tee 3 x 3 x 2");
    let wye = drop_part(&mut s, "wye");
    choose(&mut s, wye, "Branch", "2 in");
    near(cell(&s, wye, "Width"), 6.5762, "the wye, across");
    near(cell(&s, wye, "Height"), 8.0, "the wye, up");
    let slant = std::f64::consts::FRAC_1_SQRT_2;
    assert_ends(&ends(&s, wye), &[[0.0, -2.3125, 0.0, -1.0], [0.0, 5.6875, 0.0, 1.0], [3.6616, 3.6616, slant, slant]], "Wye 3 x 3 x 2");
}

#[test]
fn a_branch_above_its_run_is_drawn_at_the_runs_size() {
    let mut s = us();
    let (wide, even) = (drop_part(&mut s, "wye"), drop_part(&mut s, "wye"));
    for (id, branch) in [(wide, "4 in"), (even, "2 in")] {
        choose(&mut s, id, "Size", "2 in");
        choose(&mut s, id, "Branch", branch);
    }
    for name in ["Width", "Height"] {
        near(cell(&s, wide, name), cell(&s, even, name), name);
    }
    assert_eq!(text(&mut s, wide, "Prop.Part"), "2 in Wye, PVC");
    assert_eq!(text(&mut s, wide, "Prop.Branch"), "4 in", "the row keeps what was chosen");
}

/// The method for the reducer, at every pair of sizes: the box is a socket of the small end, the gap and a socket of the large one
/// long and as tall as the large hub, and the two ends stand at its sides. A small end that is not smaller draws the next smaller size.
#[test]
fn a_reducer_is_as_long_as_its_two_sockets_and_the_gap_between_them() {
    let row = |name: &str| PRINTED.iter().find(|(held, _)| *held == name).unwrap().1;
    let (outside, wall, socket) = (row("D"), row("W"), row("S"));
    let mut s = us();
    let id = drop_part(&mut s, "reducer");
    for large in 1..=6 {
        choose(&mut s, id, "Size", US[large]);
        for (small, name) in US.iter().enumerate().take(SMALL.1 + 1).skip(SMALL.0) {
            choose(&mut s, id, "Small", name);
            let drawn = small.min(large - 1);
            let gap = (outside[large] - outside[drawn]) / 2.0 + 0.25;
            let half = (socket[drawn] + gap + socket[large]) / 2.0;
            let what = format!("{} x {name}", US[large]);
            near(cell(&s, id, "Width"), 2.0 * half, &what);
            near(cell(&s, id, "Height"), outside[large] + 2.0 * wall[large], &what);
            assert_ends(&ends(&s, id), &[[half, 0.0, 1.0, 0.0], [-half, 0.0, -1.0, 0.0]], &what);
            assert_eq!(user(&s, id, "M"), drawn as f64, "{what}");
        }
    }
}

/// A small end that is not smaller reads as the next size down, the row keeps what was chosen; and a reducer a file puts at
/// 1-1/4 in, which its list does not have, reads as its default size.
#[test]
fn a_reducer_holds_its_small_end_below_its_large_one() {
    let mut s = us();
    let id = drop_part(&mut s, "reducer");
    assert_eq!(text(&mut s, id, "Prop.Part"), "3 x 2 in Reducer, PVC");
    choose(&mut s, id, "Small", "6 in");
    assert_eq!(text(&mut s, id, "Prop.Part"), "3 x 2 in Reducer, PVC", "a 6 in end on a 3 in one");
    assert_eq!(text(&mut s, id, "Prop.Small"), "6 in", "the row keeps what was chosen");
    choose(&mut s, id, "Size", "2 in");
    assert_eq!(text(&mut s, id, "Prop.Part"), "2 x 1-1/2 in Reducer, PVC");
    choose(&mut s, id, "Small", "2 in");
    write(&mut s, id, "Prop.Size", "\"1-1/4 in\"");
    assert_eq!(text(&mut s, id, "Prop.Part"), "3 x 2 in Reducer, PVC", "a size the list lacks reads as the default");
    near(cell(&s, id, "Width"), 3.0703, "the default size, across");
    near(cell(&s, id, "Height"), 3.932, "the default size, up");
    for odd in ["8 in", "10 in", ""] {
        write(&mut s, id, "Prop.Small", &format!("\"{odd}\""));
        assert_eq!(text(&mut s, id, "Prop.Part"), "3 x 2 in Reducer, PVC", "{odd:?}");
    }
}

#[test]
fn a_size_the_list_does_not_have_is_drawn_as_the_default_and_the_data_refuse_it() {
    let mut s = us();
    let id = drop_part(&mut s, "vent-tee");
    let default = (cell(&s, id, "Width"), cell(&s, id, "Height"));
    choose(&mut s, id, "Size", "4 in");
    assert!(cell(&s, id, "Width") > default.0 + 1.0, "another size is another box");
    // A size of the whole list that is not of this master's reads as its default too.
    for odd in ["10 in", "8 in", ""] {
        write(&mut s, id, "Prop.Size", &format!("\"{odd}\""));
        near(cell(&s, id, "Width"), default.0, &format!("{odd:?}, across"));
        near(cell(&s, id, "Height"), default.1, &format!("{odd:?}, up"));
        assert_eq!(text(&mut s, id, "Prop.Part"), "2 in Vent Tee, PVC", "{odd:?}");
    }
    let page = page(&s);
    let refused = s.execute("shapedata.set", &json!({"id": id, "page": page, "row": "Size", "value": "10 in"})).unwrap_err().to_string();
    assert!(refused.contains("10 in"), "{refused}");
}

#[test]
fn a_part_names_itself_by_its_sizes_its_type_and_its_material() {
    for (units, scale, kind, branch, want) in [
        ("us", 12.0, "sanitary-tee", None, "3 in Sanitary Tee, PVC"),
        ("us", 12.0, "sanitary-tee", Some("2 in"), "3 x 3 x 2 in Sanitary Tee, PVC"),
        ("us", 12.0, "double-wye", Some("2 in"), "3 x 3 x 2 x 2 in Double Wye, PVC"),
        ("us", 12.0, "sanitary-tee", Some("1-1/4 in"), "3 x 3 x 1-1/4 in Sanitary Tee, PVC"),
        ("metric", 20.0, "quarter-bend", None, "DN 80 1/4 Bend, PVC"),
        ("metric", 20.0, "sanitary-tee", Some("DN 50"), "DN 80 x 80 x 50 Sanitary Tee, PVC"),
        ("us", 12.0, "reducer", None, "3 x 2 in Reducer, PVC"),
        ("metric", 20.0, "reducer", None, "DN 80 x 50 Reducer, PVC"),
        ("us", 12.0, "test-tee", None, "3 in Test Tee, PVC"),
        ("us", 12.0, "p-trap", None, "1-1/2 in P-Trap, PVC"),
        ("us", 12.0, "closet-flange", None, "3 in Closet Flange, PVC"),
    ] {
        let mut s = plan(units, scale);
        let id = drop_part(&mut s, kind);
        if let Some(branch) = branch {
            choose(&mut s, id, "Branch", branch);
        }
        assert_eq!(text(&mut s, id, "Prop.Part"), want);
        // A screen reader says the same.
        let page = page(&s);
        let said = run(&mut s, "shape.alt_text", json!({"id": id, "page": page}));
        assert!(said.to_string().contains(want), "{want}: {said}");
    }
    let mut s = us();
    let id = drop_part(&mut s, "wye");
    choose(&mut s, id, "Branch", "2 in");
    choose(&mut s, id, "Material", "ABS");
    assert_eq!(text(&mut s, id, "Prop.Part"), "3 x 3 x 2 in Wye, ABS");
    // A person's own words take the formula's place, and an empty text stays empty.
    for own in ["Kitchen wye", ""] {
        choose(&mut s, id, "Part", own);
        choose(&mut s, id, "Material", "Copper");
        choose(&mut s, id, "Material", "ABS");
        assert_eq!(text(&mut s, id, "Prop.Part"), own);
    }
}

// ---- the ends ------------------------------------------------------------------------------------------------------------------------------

/// The places and the directions, plain and swapped, for every fitting at its default size.
#[test]
fn the_ends_look_the_way_a_pipe_leaves_them_and_a_swap_mirrors_them() {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let turned = |face: f64, degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        vec![[face, 0.0, 1.0, 0.0], [-face * cos, face * sin, -cos, sin]]
    };
    let run = |foot: f64, head: f64| vec![[0.0, -foot, 0.0, -1.0], [0.0, head, 0.0, 1.0]];
    let (arm, slant) = (|face: f64| [face, 0.0, 1.0, 0.0], |face: f64| [face, face, half, half]);
    let left = |[x, y, dx, dy]: [f64; 4]| [-x, y, -dx, dy];
    let forked = |mut run: Vec<[f64; 4]>, branch: [f64; 4], both: bool| {
        run.push(branch);
        if both {
            run.push(left(branch));
        }
        run
    };
    let wye = (5.0 + 1.5) * half;
    for (kind, want) in [
        ("quarter-bend", turned(4.5625, 90.0)),
        ("long-sweep-quarter-bend", turned(5.5625, 90.0)),
        ("vent-quarter-bend", turned(2.257_812_5, 90.0)),
        ("sixth-bend", turned(3.1875, 60.0)),
        ("eighth-bend", turned(3.25, 45.0)),
        ("sixteenth-bend", turned(2.3125, 22.5)),
        ("sanitary-tee", forked(run(4.5625, 3.3125), arm(4.5625), false)),
        ("double-sanitary-tee", forked(run(4.5625, 3.3125), arm(4.5625), true)),
        ("vent-tee", forked(run(2.257_812_5, 2.257_812_5), arm(2.257_812_5), false)),
        ("wye", forked(run(3.125, 6.5), slant(wye), false)),
        ("double-wye", forked(run(3.125, 6.5), slant(wye), true)),
        ("combination-wye-eighth-bend", forked(run(9.0625, 0.4375), arm(9.0625), false)),
        ("test-tee", run(3.4375, 3.4375)),
        ("coupling", vec![[1.593_75, 0.0, 1.0, 0.0], [-1.593_75, 0.0, -1.0, 0.0]]),
        ("reducer", vec![[1.535_156_25, 0.0, 1.0, 0.0], [-1.535_156_25, 0.0, -1.0, 0.0]]),
        ("cleanout", vec![[0.0, 0.0, 0.0, -1.0]]),
        ("cap", vec![[0.0, 0.0, 0.0, -1.0]]),
        ("p-trap", vec![[5.343_75, 3.859_375, 1.0, 0.0], [0.0, 2.468_75, 0.0, 1.0]]),
        ("closet-flange", vec![[0.0, -2.75, 0.0, -1.0]]),
    ] {
        let mut s = us();
        let id = drop_part(&mut s, kind);
        assert_ends(&ends(&s, id), &want, kind);
        let size = (cell(&s, id, "Width"), cell(&s, id, "Height"));
        write(&mut s, id, "User.Swap", "1");
        let mirrored: Vec<[f64; 4]> = want.iter().map(|end| left(*end)).collect();
        assert_ends(&ends(&s, id), &mirrored, &format!("{kind}, swapped"));
        near(cell(&s, id, "Width"), size.0, "a swap keeps the width");
        near(cell(&s, id, "Height"), size.1, "and the height");
        assert_eq!(cell(&s, id, "FlipX"), 0.0, "{kind}: no flip is written");
    }
}

#[test]
fn a_pipe_has_an_end_at_each_side_and_its_thickness_follows_its_size() {
    let mut s = us();
    let id = drop_part(&mut s, "pipe");
    let points = crate::draw::connection_points(s.document().unwrap(), page(&s), id);
    let got: Vec<[f64; 4]> = points.iter().map(|p| [p.x, p.y, p.dir_x, p.dir_y]).collect();
    assert_ends(&got, &[[72.0, 48.0, 1.0, 0.0], [48.0, 48.0, -1.0, 0.0]], "a pipe across");
    choose(&mut s, id, "Size", "6 in");
    near(cell(&s, id, "Height"), 6.625, "a 6 in pipe");
    near(number(&s, id, &crate::schedule::parts::prop("Length")), 24.0, "its length");
    // An end that moves sets the length, and the height stays guarded.
    let page = page(&s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "EndX", "formula": "84 in"}));
    near(number(&s, id, &crate::schedule::parts::prop("Length")), 36.0, "the pipe made longer");
    near(cell(&s, id, "Width"), 36.0, "between its ends");
    assert!(s.execute("sheet.set_cell", &json!({"id": id, "page": page, "cell": "Height", "formula": "1 in"})).is_err(), "the thickness is guarded");
}

// ---- scale, look and label -----------------------------------------------------------------------------------------------------------------

/// Beyond the range of eight a part keeps its size on paper, and the length of a pipe stays the one of the world.
#[test]
fn a_part_on_a_page_at_one_to_one_keeps_its_size_on_paper() {
    for (units, master, length) in [("us", 12.0, 24.0), ("metric", 20.0, 600.0 / MM)] {
        let mut s = plan(units, 1.0);
        // The wye stands clear of the pipe: on it, it would be cut into it.
        let (pipe, wye) = (drop_part(&mut s, "pipe"), drop_at(&mut s, "wye", 60.0, 84.0));
        near(user(&s, pipe, "K") * master, 1.0, "the factor of the scale");
        near(cell(&s, pipe, "Width") * master, length, "the pipe, across");
        near(cell(&s, pipe, "Height") * master, 3.5, "the pipe, up");
        near(number(&s, pipe, &crate::schedule::parts::prop("Length")), length, "its length in the world");
        near(cell(&s, wye, "Width") * master, 7.9524, "the wye, across");
        near(cell(&s, wye, "Height") * master, 9.625, "the wye, up");
        choose(&mut s, wye, "Branch", if units == "us" { "2 in" } else { "DN 50" });
        near(cell(&s, wye, "Width") * master, 6.5762, "3 x 3 x 2, across");
        near(cell(&s, wye, "Height") * master, 8.0, "3 x 3 x 2, up");
    }
}

#[test]
fn a_vent_is_dashed_a_material_has_its_fill_and_a_persons_own_look_stays() {
    let mut s = us();
    for kind in ["wye", "pipe"] {
        let id = drop_part(&mut s, kind);
        assert_eq!(cell(&s, id, "FillPattern"), 1.0, "{kind} is filled");
        near(cell(&s, id, "LineWeight") * 72.0, 0.75, "the line in points");
        for (service, pattern) in [("Vent", 2.0), ("Drain", 1.0), ("Waste", 1.0)] {
            choose(&mut s, id, "Service", service);
            assert_eq!(cell(&s, id, "LinePattern"), pattern, "{kind}: {service}");
        }
        for (material, fill) in [("ABS", "#cdd0d4"), ("Cast iron", "#e1ded8"), ("Copper", "#f0d6c4"), ("Clay", "#fafaf6"), ("PVC", "#fafaf6")] {
            choose(&mut s, id, "Material", material);
            assert_eq!(text(&mut s, id, "FillForegnd").to_lowercase(), fill, "{kind}: {material}");
        }
        write(&mut s, id, "LinePattern", "4");
        for service in ["Vent", "Drain"] {
            choose(&mut s, id, "Service", service);
            assert_eq!(cell(&s, id, "LinePattern"), 4.0, "{kind}: a person's own pattern, {service}");
        }
    }
    for kind in ["vent-quarter-bend", "vent-tee"] {
        let id = drop_part(&mut s, kind);
        assert_eq!((text(&mut s, id, "Prop.Service").as_str(), cell(&s, id, "LinePattern")), ("Vent", 2.0), "{kind}");
    }
}

#[test]
fn the_label_shows_the_sizes_on_a_pipe_and_on_a_fitting_that_is_asked_to() {
    let mut s = us();
    let (pipe, tee) = (drop_part(&mut s, "pipe"), drop_part(&mut s, "sanitary-tee"));
    assert_eq!((words(&s, pipe).as_str(), words(&s, tee).as_str()), ("3 in", ""));
    choose(&mut s, pipe, "Size", "4 in");
    assert_eq!(words(&s, pipe), "4 in");
    let on = page(&s);
    run(&mut s, "shape.run_action", json!({"id": tee, "page": on, "row": "ShowSize"}));
    assert_eq!(words(&s, tee), "3 in");
    choose(&mut s, tee, "Branch", "2 in");
    assert_eq!(words(&s, tee), "3 x 3 x 2 in");
    run(&mut s, "shape.run_action", json!({"id": tee, "page": on, "row": "ShowSize"}));
    assert_eq!(words(&s, tee), "");
    // Upright whatever the turn, and under a flip too, where the block turns the other way.
    run(&mut s, "shape.rotate", json!({"ids": [tee], "page": on, "angle": 30.0}));
    near(cell(&s, tee, "TxtAngle"), -30.0_f64.to_radians(), "turned");
    run(&mut s, "shape.flip", json!({"ids": [tee], "page": on, "axis": "horizontal"}));
    near(cell(&s, tee, "TxtAngle"), cell(&s, tee, "Angle"), "flipped");
    // A person's own words take the label's place, shown or not.
    run(&mut s, "shape.set_text", json!({"id": tee, "page": on, "text": "Under the sink"}));
    assert_eq!(words(&s, tee), "Under the sink");
    // Each holds its label as its own text, in the words of its units: an `.odg` has no master to take one from.
    for (units, scale, shown) in [("us", 12.0, "3 in"), ("metric", 20.0, "DN 80")] {
        let mut s = plan(units, scale);
        for (kind, shown) in [("pipe", shown), ("sanitary-tee", "")] {
            let id = drop_part(&mut s, kind);
            assert_eq!(words(&s, id), shown, "{units} {kind}");
            let doc = s.document().unwrap();
            let own = doc.shape(&doc.find_shape(Owner::Page(page(&s)), id).unwrap()).unwrap().text.clone();
            let parts = own.unwrap_or_else(|| panic!("{units} {kind}: no text of its own")).parts.clone();
            assert!(matches!(&parts[..], [TextPart::Fld { ix: 0, text }] if **text == *shown), "{units} {kind}: {parts:?}");
        }
    }
}
