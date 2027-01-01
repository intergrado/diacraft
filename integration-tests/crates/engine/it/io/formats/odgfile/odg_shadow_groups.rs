//! **The shadow of a group and of its members in an `.odg`**: the figure a group draws itself says the shadow the group shows, wherever the
//! group has it from, and a member of a group goes on taking its shadow from its master after the file is opened again. The drawings are composed from the format's own specification.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, cell, shape_with};
use serde_json::{Value as Json, json};

use crate::draw::alt_text::alt_text_files::{first_page, ids, reopened};
use crate::io::formats::odgfile::odg_file::{assert_new_file_clean, save, save_loose};
use crate::io::formats::odgfile::odg_shadow::{attr, inches, opened_quietly, saved, start_tag};
use crate::io::formats::odgfile::odg_shadow_defaults::graphics_of;
use crate::run;
use crate::support::odg_build::{DRAWING, Dir, Drawing, content_of, package, part_bytes, rect_on};

/// The master of the drawings, a group of two boxes, and the master of one box.
const PAIR: u32 = 3;
const SINGLE: u32 = 4;

/// The instance of [`PAIR`] on the page, or the group that takes its place, and its two members.
const GROUP: u32 = 10;
const MEMBERS: [u32; 2] = [16, 17];

/// The cells an `.odg`'s shadow markup stands for.
const CELLS: [&str; 6] = ["ShdwPattern", "ShapeShdwType", "ShdwForegnd", "ShdwForegndTrans", "ShapeShdwOffsetX", "ShapeShdwOffsetY"];

/// The outline of a box, in shares of its size.
const BOX: &str = concat!(
    r#"<Section N="Geometry" IX="0"><Row T="RelMoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="RelLineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row>"#,
    r#"<Row T="RelLineTo" IX="3"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row><Row T="RelLineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row>"#,
    r#"<Row T="RelLineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#
);

/// What a style says of a shadow: `draw:shadow`, the colour, the opacity and the offsets in inches to the right and down.
type Said = (Option<String>, Option<String>, Option<String>, Option<(f64, f64)>);

/// A shadow in this colour, 40 percent seen through, 0.2 in to the right and 0.1 in down, of the type `kind`.
fn shadow(kind: &str, colour: &str) -> String {
    let values = ["1", kind, colour, "0.4", "0.2", "-0.1"];
    CELLS.iter().zip(values).map(|(name, value)| cell(name, value)).collect()
}

/// A frame of this size with its middle at (`x`, `y`), a line and a fill.
fn framed(x: &str, y: &str, width: &str, height: &str) -> String {
    let frame = [("PinX", x), ("PinY", y), ("Width", width), ("Height", height)].map(|(name, value)| cell(name, value)).concat();
    let middle: f64 = width.parse::<f64>().unwrap() / 2.0;
    let across: f64 = height.parse::<f64>().unwrap() / 2.0;
    format!(
        r##"{frame}<Cell N="LocPinX" V="{middle}" F="Width*0.5"/><Cell N="LocPinY" V="{across}" F="Height*0.5"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineWeight" V="0.01"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#ffcc00"/>"##
    )
}

/// The group `id`, 2 by 1 in, of two boxes of half an inch: it holds these cells and this outline, and its members these cells.
fn group(id: u32, of: [u32; 2], (x, y): (&str, &str), own: &str, members: [&str; 2]) -> String {
    let boxes: String = of
        .iter()
        .zip(["0.5", "1.5"])
        .zip(members)
        .map(|((id, x), more)| {
            shape_with(*id, &format!(r#" Type="Shape" NameU="m{x}" Name="m{x}""#), &format!("{}{more}{BOX}", framed(x, "0.5", "0.5", "0.5")))
        })
        .collect();
    shape_with(id, r#" Type="Group" NameU="g" Name="g""#, &format!("{}{own}<Shapes>{boxes}</Shapes>", framed(x, y, "2", "1")))
}

/// What a group holds to draw the outline of a box behind its members.
fn figure() -> String {
    format!("{}{BOX}", cell("DisplayMode", "1"))
}

/// A drawing of the page with these cells, with the shapes `shapes` and the masters [`PAIR`], which holds `own` and whose members hold `members`, and [`SINGLE`], which holds `single`.
fn drawing(sheet: &str, shapes: &str, (own, members, single): (&str, [&str; 2], &str)) -> Vec<u8> {
    let pair = MasterSpec::new(PAIR, "Pair").shapes(&group(5, [6, 7], ("1", "0.5"), own, members));
    let one =
        MasterSpec::new(SINGLE, "Single").shapes(&shape_with(5, r#" Type="Shape""#, &format!("{}{single}{BOX}", framed("0.5", "0.5", "1", "1"))));
    let page = format!("{}{}{sheet}", cell("PageWidth", "11"), cell("PageHeight", "8.5"));
    VsdxBuilder::new().master(pair).master(one).page(PageSpec::new(1, "Page-1").sheet(&page).shapes(shapes)).build()
}

/// An instance of [`PAIR`] that holds these cells of its own, and lists its two members with none.
fn instance(own: &str) -> String {
    let members: String = MEMBERS.iter().zip([6, 7]).map(|(id, of)| shape_with(*id, &format!(r#" Type="Shape" MasterShape="{of}""#), "")).collect();
    shape_with(
        GROUP,
        &format!(r#" Master="{PAIR}" Type="Group" NameU="g" Name="g""#),
        &format!("{}{}{own}<Shapes>{members}</Shapes>", cell("PinX", "4"), cell("PinY", "5")),
    )
}

/// The VSDX drawing `bytes`, opened and saved as a new `.odg` with nothing lost: the folder, the path and the session that saved it.
#[track_caller]
fn made(bytes: &[u8]) -> (Dir, String, Session) {
    let dir = Dir::new();
    let mut s = reopened(&dir.write("a.vsdx", bytes));
    let path = dir.path("a.odg");
    let answer = run(&mut s, "file.save_as", json!({ "path": path }));
    assert_new_file_clean(&answer, "the save as a new file");
    (dir, path, s)
}

/// The graphic properties of the style of the one figure that a group of the file at `path` draws itself. The mark is looked for under any prefix: a save into a file that declares `diacraft` in some of
/// its elements writes a new style with a prefix that none of them declares (`diacraft1`), bound to the same namespace.
#[track_caller]
fn figure_style(path: &str) -> String {
    const MARK: &str = ":face=\"1\"";
    let content = content_of(&std::fs::read(path).unwrap());
    let mark = content.find(MARK).unwrap_or_else(|| panic!("no figure of a group: {content}"));
    assert_eq!(content.matches(MARK).count(), 1, "one figure");
    start_tag(&content[content[..mark].rfind("<style:graphic-properties").expect("its style")..]).to_owned()
}

/// What the start tag of graphic properties says of a shadow.
fn said(tag: &str) -> Said {
    let offset = |axis: &str| attr(tag, &format!("draw:shadow-offset-{axis}")).map(|text| (inches(&text) * 1000.0).round() / 1000.0);
    (
        attr(tag, "draw:shadow"),
        attr(tag, "draw:shadow-color").map(|colour| colour.to_ascii_lowercase()),
        attr(tag, "draw:shadow-opacity"),
        offset("x").zip(offset("y")),
    )
}

/// The shadow of [`shadow`] in the file, moved to (`x`, `y`): `shown` as `draw:shadow` says.
fn a_shadow(shown: &str, colour: &str, x: f64, y: f64) -> Said {
    (Some(shown.to_owned()), Some(colour.to_owned()), Some("60%".to_owned()), Some((x, y)))
}

/// Each shadow cell of the shape `id`: its value, and whether the shape holds it itself (`local`) or has it from above (`inherited`, `default`).
fn shadow_cells(s: &mut Session, id: u32) -> Vec<(String, String)> {
    let page = first_page(s);
    CELLS
        .iter()
        .map(|name| {
            let found = run(s, "sheet.cell", json!({ "page": page, "id": id, "cell": name }));
            let text = |key: &str| found[key].as_str().map_or_else(|| found[key].to_string(), str::to_ascii_lowercase);
            (text("value"), text("origin"))
        })
        .collect()
}

/// The shape `id` holds no shadow cell itself, and shows the shadow of its master, whose colour is `colour`.
#[track_caller]
fn assert_follows_its_master(s: &mut Session, id: u32, colour: &str, what: &str) {
    let cells = shadow_cells(s, id);
    assert!(cells.iter().all(|(_, origin)| origin == "inherited"), "{what}: shape {id}: {cells:?}");
    assert_eq!(cells[2].0, colour, "{what}: shape {id}");
}

/// The cell `cell` of the sheet that `sheet` names set to `formula`, as the ShapeSheet window does.
fn set(s: &mut Session, sheet: Json, cell: &str, formula: &str) {
    let mut params = sheet;
    params["cell"] = json!(cell);
    params["formula"] = json!(formula);
    assert_eq!(run(s, "sheet.set_cell", params.clone())["changed"], true, "{params}");
}

// ---- the figure a group draws itself --------------------------------------------------------------------------------------------------

/// **A group that draws an outline and holds a shadow of its own**: its figure has that shadow in the file, and DiaCraft reads the group back as it was.
#[test]
fn a_group_s_own_shadow_is_on_the_figure_it_draws() {
    let own = format!("{}{}", shadow("1", "#102030"), figure());
    let (_dir, path, mut s) = made(&drawing("", &group(GROUP, MEMBERS, ("4", "5"), &own, ["", ""]), ("", ["", ""], "")));
    let want = shadow_cells(&mut s, GROUP);
    assert_eq!(said(&figure_style(&path)), a_shadow("visible", "#102030", 0.2, 0.1), "{}", figure_style(&path));
    let mut back = opened_quietly(&path);
    assert_eq!(shadow_cells(&mut back, GROUP), want);
    assert_eq!(save(&mut back)["edited"], false, "a save of what was opened is no edit");
}

/// The blur of the shadow is in the file for the programs that draw it, as a shape's is.
#[test]
fn the_blur_of_a_group_s_shadow_is_on_its_figure() {
    let own = format!("{}{}{}", shadow("1", "#102030"), cell("ShapeShdwBlur", "0.05"), figure());
    let (_dir, path, _) = made(&drawing("", &group(GROUP, MEMBERS, ("4", "5"), &own, ["", ""]), ("", ["", ""], "")));
    assert!(attr(&figure_style(&path), "loext:shadow-blur").is_some(), "{}", figure_style(&path));
}

/// **A shadow that the group has from its master** is on its figure, and the group goes on taking it from the master: when the master's shadow changes, the next save says the new one, in the session that
/// made the file and in one that opened it.
#[test]
fn a_shadow_from_the_master_of_a_group_is_on_the_figure_and_follows_the_master() {
    let of_master = format!("{}{}", shadow("1", "#102030"), figure());
    let bytes = drawing("", &instance(""), (&of_master, ["", ""], ""));
    for opened in [false, true] {
        let (_dir, path, mut s) = made(&bytes);
        assert_eq!(said(&figure_style(&path)), a_shadow("visible", "#102030", 0.2, 0.1), "{}", figure_style(&path));
        if opened {
            s = opened_quietly(&path);
        }
        assert_follows_its_master(&mut s, GROUP, "#102030", &format!("opened {opened}"));
        set(&mut s, json!({ "master": PAIR, "id": 5 }), "ShdwForegnd", "RGB(170,0,0)");
        save(&mut s);
        assert_eq!(said(&figure_style(&path)), a_shadow("visible", "#aa0000", 0.2, 0.1), "opened {opened}: the new colour");
        assert_follows_its_master(&mut opened_quietly(&path), GROUP, "#aa0000", &format!("opened {opened}, after the change"));
        assert_eq!(save_loose(&mut s)["edited"], false, "opened {opened}: a second save is no edit");
    }
}

/// **An inner shadow is hidden in the file, wherever its type comes from**: the group's master, the group itself, and the page's default. ODF has no inner shadow, and an outer one at the same place would
/// be another picture. DiaCraft reads the inner one back.
#[test]
fn an_inner_shadow_of_a_group_is_hidden_on_its_figure_wherever_it_comes_from() {
    let master = drawing("", &instance(""), (&format!("{}{}", shadow("3", "#102030"), figure()), ["", ""], ""));
    let own = drawing("", &group(GROUP, MEMBERS, ("4", "5"), &format!("{}{}", shadow("3", "#102030"), figure()), ["", ""]), ("", ["", ""], ""));
    // The pattern is the group's own and the type its master's.
    let mixed = drawing("", &instance(&cell("ShdwPattern", "1")), (&format!("{}{}", shadow("3", "#102030"), figure()), ["", ""], ""));
    for (what, bytes) in [("the master", master), ("the group", own), ("the pattern alone the group's", mixed)] {
        let (_dir, path, mut s) = made(&bytes);
        let want = shadow_cells(&mut s, GROUP);
        assert_eq!(want[1].0.parse::<f64>().unwrap(), 3.0, "{what}: an inner shadow");
        assert_eq!(said(&figure_style(&path)), a_shadow("hidden", "#102030", 0.2, 0.1), "{what}: {}", figure_style(&path));
        assert_eq!(shadow_cells(&mut opened_quietly(&path), GROUP), want, "{what}");
    }
}

/// **A shadow of the page's default type** is where the page's offsets put it, and hidden where the page's type is an inner one.
#[test]
fn a_group_whose_shadow_takes_the_page_s_type_has_the_page_s_offsets_on_its_figure() {
    for (kind, shown) in [("1", "visible"), ("3", "hidden")] {
        let page = [("ShdwType", kind), ("ShdwOffsetX", "0.125"), ("ShdwOffsetY", "-0.25")].map(|(name, value)| cell(name, value)).concat();
        let own = format!("{}{}", shadow("0", "#102030"), figure());
        let (_dir, path, mut s) = made(&drawing(&page, &group(GROUP, MEMBERS, ("4", "5"), &own, ["", ""]), ("", ["", ""], "")));
        assert_eq!(said(&figure_style(&path)), a_shadow(shown, "#102030", 0.125, 0.25), "the page's type {kind}: {}", figure_style(&path));
        let want = shadow_cells(&mut s, GROUP);
        assert_eq!(shadow_cells(&mut opened_quietly(&path), GROUP), want, "the page's type {kind}");
    }
}

/// A group with no shadow says none on its figure, as before.
#[test]
fn a_group_with_no_shadow_says_none_on_its_figure() {
    let (_dir, path, _) = made(&drawing("", &group(GROUP, MEMBERS, ("4", "5"), &figure(), ["", ""]), ("", ["", ""], "")));
    assert_eq!(said(&figure_style(&path)), (None, None, None, None), "{}", figure_style(&path));
}

/// **A file whose DiaCraft data another program left out**: the group takes the shadow of its figure with its outline, its fill and its line.
#[test]
fn a_group_read_without_diacraft_s_data_has_the_shadow_of_its_figure() {
    let own = format!("{}{}", shadow("1", "#102030"), figure());
    let (dir, path, _) = made(&drawing("", &group(GROUP, MEMBERS, ("4", "5"), &own, ["", ""]), ("", ["", ""], "")));
    let bytes = std::fs::read(&path).unwrap();
    let kept = ["content.xml", "styles.xml", "meta.xml"].into_iter().filter_map(|name| Some((name.to_owned(), part_bytes(&bytes, name)?)));
    let mut s = reopened(&dir.write("theirs.odg", &package(DRAWING, kept.collect())));
    let id = ids(&s)[0];
    let values: Vec<String> = shadow_cells(&mut s, id).into_iter().map(|(value, _)| value).collect();
    assert_eq!((values[0].parse::<f64>().unwrap(), values[1].parse::<f64>().unwrap(), values[2].as_str()), (1.0, 1.0, "#102030"), "{values:?}");
}

// ---- the style that a group of another program names -------------------------------------------------------------------------------------

/// **A group that names a style of its own**, with a shadow the page makes an inner one: the style says it is hidden, as that of the shape beside it does, in a save into the file and in a file written
/// anew from a `.diacraft` file. DiaCraft reads both back as they were.
#[test]
fn a_group_on_a_style_says_a_shadow_the_page_makes_an_inner_one_is_hidden() {
    let mut theirs = Drawing::new();
    theirs.auto.push_str(
        r##"<style:style style:name="gr9" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#3465a4" draw:shadow="visible" draw:shadow-color="#808080" draw:shadow-offset-x="0.3cm" draw:shadow-offset-y="0.3cm"/></style:style>"##,
    );
    let boxes = [("a", 2.0), ("b", 7.0)].map(|(name, x)| rect_on("gr1", name, (x, 2.0, 3.0, 2.0), "")).concat();
    let theirs = theirs
        .page(&format!(r#"<draw:g draw:name="g" draw:style-name="gr9">{boxes}</draw:g>{}"#, rect_on("gr9", "beside", (7.0, 8.0, 3.0, 2.0), "")));
    let dir = Dir::new();
    let first = dir.write("theirs.odg", &theirs.bytes());
    for anew in [false, true] {
        let mut s = reopened(&first);
        let (page, shapes) = (first_page(&s), ids(&s));
        set(&mut s, json!({ "page": page }), "ShdwType", "3");
        for id in &shapes {
            set(&mut s, json!({ "page": page, "id": id }), "ShapeShdwType", "0");
        }
        let want: Vec<_> = shapes.iter().map(|id| shadow_cells(&mut s, *id)).collect();
        if anew {
            let kept = saved(&mut s, &dir, "kept.diacraft");
            s = reopened(&kept);
        }
        let path = saved(&mut s, &dir, if anew { "anew.odg" } else { "into.odg" });
        for name in ["g", "beside"] {
            assert_eq!(attr(&graphics_of(&path, name), "draw:shadow").as_deref(), Some("hidden"), "anew {anew}: {name}");
        }
        let mut back = opened_quietly(&path);
        let found: Vec<_> = ids(&back).iter().map(|id| shadow_cells(&mut back, *id)).collect();
        assert_eq!(found, want, "anew {anew}");
        // The page's shadow is an outer one again, and the group's own type too.
        let group = ids(&back)[0];
        let page = first_page(&back);
        set(&mut back, json!({ "page": page, "id": group }), "ShapeShdwType", "1");
        save_loose(&mut back);
        assert_eq!(attr(&graphics_of(&path, "g"), "draw:shadow").as_deref(), Some("visible"), "anew {anew}: an outer shadow");
    }
}

// ---- the members ------------------------------------------------------------------------------------------------------------------------

/// **The members of an instance of a group go on taking their shadow from its master**: none holds a shadow cell when the file is opened again, the markup says the shadow each shows, and a change of the
/// master's shadow is theirs.
#[test]
fn members_of_an_instance_take_their_shadow_from_the_master_after_a_reopen() {
    let members = [shadow("1", "#334455"), shadow("3", "#445566")];
    let (_dir, path, _) = made(&drawing("", &instance(""), ("", [&members[0], &members[1]], "")));
    let content = content_of(&std::fs::read(&path).unwrap());
    assert!(content.contains("draw:shadow=\"visible\"") && content.contains("draw:shadow=\"hidden\""), "{content}");
    let mut s = opened_quietly(&path);
    assert_follows_its_master(&mut s, MEMBERS[0], "#334455", "opened");
    assert_follows_its_master(&mut s, MEMBERS[1], "#445566", "opened");
    for of in [6, 7] {
        set(&mut s, json!({ "master": PAIR, "id": of }), "ShdwForegnd", "RGB(170,0,0)");
    }
    for member in MEMBERS {
        assert_follows_its_master(&mut s, member, "#aa0000", "the master's shadow changed");
    }
    save(&mut s);
    let mut back = opened_quietly(&path);
    for member in MEMBERS {
        assert_follows_its_master(&mut back, member, "#aa0000", "saved again");
    }
}

/// The same for a group that a person makes of three shapes of a master.
#[test]
fn members_of_a_group_made_of_three_shapes_take_their_shadow_from_their_master_after_a_reopen() {
    let one = |id: u32, x: &str| {
        shape_with(
            id,
            &format!(r#" Master="{SINGLE}" Type="Shape" NameU="s{id}" Name="s{id}""#),
            &format!("{}{}", cell("PinX", x), cell("PinY", "5")),
        )
    };
    let shapes = [(1, "2"), (2, "4"), (3, "6")].map(|(id, x)| one(id, x)).concat();
    let dir = Dir::new();
    let mut s = reopened(&dir.write("a.vsdx", &drawing("", &shapes, ("", ["", ""], &shadow("1", "#556677")))));
    run(&mut s, "shape.group", json!({ "page": 1, "ids": [1, 2, 3] }));
    let path = saved(&mut s, &dir, "a.odg");
    let mut back = opened_quietly(&path);
    for id in [1, 2, 3] {
        assert_follows_its_master(&mut back, id, "#556677", "opened");
    }
    set(&mut back, json!({ "master": SINGLE, "id": 5 }), "ShdwForegnd", "RGB(170,0,0)");
    save(&mut back);
    let mut again = opened_quietly(&path);
    for id in [1, 2, 3] {
        assert_follows_its_master(&mut again, id, "#aa0000", "the master's shadow changed");
    }
}
