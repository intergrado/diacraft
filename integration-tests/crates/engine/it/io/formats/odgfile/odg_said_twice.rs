//! **A shape whose own style says a property that the style above it says as well is saved after every edit of its look.** Other programs repeat the attributes of a common style in the automatic one,
//! those of a hidden shadow among them. A read makes no cell of the shape for a value that is said twice, and what DiaCraft's data of the shadow is stamped with is the shadow that the shape's own style
//! says.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{assert_clean, found_by_the_check, save};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, P1, content_of, open_bytes_in, open_drawing, part_of, rect_on};

const COLOUR: &str = r##"draw:shadow-color="#808080""##;
const OFFSETS: &str = r#"draw:shadow-offset-x="0.2cm" draw:shadow-offset-y="0.2cm""#;
const OPACITY: &str = r#"draw:shadow-opacity="40%""#;

/// The hidden shadow that other programs say of a shape that shows none.
const HIDDEN: [&str; 3] = [r#"draw:shadow="hidden""#, COLOUR, OFFSETS];
const SHOWN: [&str; 4] = [r#"draw:shadow="visible""#, COLOUR, OFFSETS, OPACITY];

/// Every property of a look that a read makes a cell of, by itself or with those it needs.
const PROPERTIES: [&str; 30] = [
    r#"draw:fill="solid""#,
    r#"draw:fill="none""#,
    r##"draw:fill-color="#729fcf""##,
    r#"draw:opacity="60%""#,
    r#"draw:fill="gradient" draw:fill-gradient-name="Dawn""#,
    r#"draw:fill="hatch" draw:fill-hatch-name="Lines""#,
    r#"draw:fill="hatch" draw:fill-hatch-name="Lines" draw:fill-hatch-solid="true""#,
    r#"draw:stroke="solid""#,
    r#"draw:stroke="none""#,
    r#"draw:stroke="dash" draw:stroke-dash="Dash""#,
    r#"svg:stroke-width="0.1cm""#,
    r##"svg:stroke-color="#3465a4""##,
    r#"svg:stroke-opacity="50%""#,
    r#"svg:stroke-linecap="butt""#,
    r#"draw:stroke-linejoin="miter""#,
    r#"draw:marker-start="Arrow" draw:marker-start-width="0.3cm""#,
    r#"draw:marker-end="Arrow" draw:marker-end-width="0.3cm""#,
    r#"draw:textarea-vertical-align="middle""#,
    r#"draw:textarea-horizontal-align="center""#,
    r#"fo:padding="0.4cm""#,
    r#"fo:padding-left="0.4cm""#,
    r#"fo:padding-top="0.3cm" fo:padding-bottom="0.3cm" fo:padding-left="0.4cm" fo:padding-right="0.4cm""#,
    r#"fo:wrap-option="wrap""#,
    r#"draw:shadow="hidden""#,
    r#"draw:shadow="visible""#,
    r##"draw:shadow-color="#808080""##,
    r#"draw:shadow-offset-x="0.2cm""#,
    r#"draw:shadow-offset-y="0.2cm""#,
    r#"draw:shadow-opacity="40%""#,
    r#"style:writing-mode="tb-rl""#,
];

/// What the properties name.
const NAMED: &str = concat!(
    r##"<draw:gradient draw:name="Dawn" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:start-intensity="100%" draw:end-intensity="100%" draw:angle="0" draw:border="0%"/>"##,
    r##"<draw:hatch draw:name="Lines" draw:style="single" draw:color="#3465a4" draw:distance="0.2cm" draw:rotation="450"/>"##,
    r#"<draw:marker draw:name="Arrow" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/>"#,
    r#"<draw:stroke-dash draw:name="Dash" draw:style="rect" draw:dots1="1" draw:dots1-length="0.2cm" draw:distance="0.2cm"/>"#
);

/// The cells of a shadow.
const CELLS: [&str; 6] = ["ShdwPattern", "ShapeShdwType", "ShdwForegnd", "ShdwForegndTrans", "ShapeShdwOffsetX", "ShapeShdwOffsetY"];

/// Where the style above the shape's own says a look.
#[derive(Clone, Copy, Debug)]
enum Above {
    /// In the common style that the shape's own one names.
    Next,
    /// In the common style above that one.
    Two,
    /// In the default style of the family.
    Default,
}

type Step = (&'static str, Value);

/// A drawing of a rectangle whose own style says `own` and the common style above it `above`, alone or in a group.
fn drawing(own: &[&str], above: &[&str], in_a_group: bool) -> Drawing {
    drawn(&own.join(" "), (Above::Next, &above.join(" ")), in_a_group)
}

fn drawn(own: &str, (place, above): (Above, &str), in_a_group: bool) -> Drawing {
    // What every shape shows, but for the attributes that `above` says.
    let look = [r#"draw:fill="solid""#, r##"draw:fill-color="#729fcf""##, r#"draw:stroke="solid""#, r##"svg:stroke-color="#3465a4""##];
    let name = |attribute: &str| format!("{}=", attribute.split('=').next().unwrap());
    let look: Vec<&str> = look.into_iter().filter(|attribute| !above.contains(&name(attribute))).collect();
    let properties = format!("<style:graphic-properties {} {above}/>", look.join(" "));
    let common = match place {
        Above::Next => format!(r#"<style:style style:name="standard" style:family="graphic">{properties}</style:style>"#),
        Above::Two => format!(
            r#"<style:style style:name="root" style:family="graphic">{properties}</style:style><style:style style:name="standard" style:family="graphic" style:parent-style-name="root"/>"#
        ),
        Above::Default => format!(
            r#"<style:default-style style:family="graphic">{properties}</style:default-style><style:style style:name="standard" style:family="graphic"/>"#
        ),
    };
    let mut drawing = Drawing::new().common(&format!("{NAMED}{common}"));
    drawing.auto = format!(
        r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties {own}/></style:style>{P1}"#
    );
    let shape = |name: &str, y: f64| rect_on("gr1", name, (2.0, y, 4.0, 2.0), "");
    drawing.page(&if in_a_group { format!("<draw:g>{}{}</draw:g>", shape("Box", 2.0), shape("Other", 6.0)) } else { shape("Box", 2.0) })
}

/// The `ID` of the box and what its shadow's cells hold: each formula and value.
fn the_box(s: &Session) -> (u32, Vec<Option<(String, String)>>) {
    let page = &s.document().unwrap().pages.get(0).unwrap().shapes;
    let mut shapes = page.iter().flat_map(|shape| std::iter::once(shape).chain(shape.children.iter()));
    let shape = shapes.find(|shape| shape.name.as_deref() == Some("Box")).unwrap();
    let held = |name: &&str| {
        let cell = shape.sheet.cell(name)?;
        Some((cell.formula.text()?.to_owned(), cell.value.as_ref()?.text().to_owned()))
    };
    (shape.id, CELLS.iter().map(held).collect())
}

/// Saves the drawing, which is an edit, and once more, which is none, and opens the file: a cell of the shadow with a formula of its own has it there. A save that is refused says `what` it was to save.
#[track_caller]
fn saved_once(dir: &Dir, s: &mut Session, what: &str) -> Vec<u8> {
    let first = s.execute("file.save", &json!({})).unwrap_or_else(|e| panic!("{what}: {e}"));
    assert_clean(&first, &format!("{what}{}", found_by_the_check(s, &first)));
    assert_eq!(first["edited"], true, "{what}: {first}");
    let again = save(s);
    assert_eq!(again["edited"], false, "{what}: a save with nothing changed is no edit: {again}");
    let bytes = dir.read("a.odg");
    assert_eq!(the_box(&open_bytes_in(dir, "b.odg", &bytes)), the_box(s), "{what}: opened again");
    bytes
}

/// The rectangle's automatic style in the file.
fn own_style(bytes: &[u8]) -> String {
    let content = content_of(bytes);
    let shape = &content[content.find(r#"draw:name="Box""#).unwrap()..];
    let start = content[..content.len() - shape.len()].rfind('<').unwrap();
    let name = content[start..].split_once(r#"draw:style-name=""#).unwrap().1.split_once('"').unwrap().0;
    let style = &content[content.find(&format!(r#"<style:style style:name="{name}""#)).unwrap()..];
    style[..style.find("</style:style>").unwrap()].to_owned()
}

/// The edits `steps` on every drawing whose own style says one or more of `attributes` and the one above it all of them, each saved.
fn swept(attributes: &[&'static str], steps: &dyn Fn(u32) -> Vec<Vec<Step>>) {
    let all = [&[][..], &attributes[..1], &attributes[1..2], &attributes[2..3], attributes];
    for in_a_group in [false, true] {
        for own in all {
            let what = format!("own {own:?}, in a group {in_a_group}");
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawing(own, attributes, in_a_group));
            let id = the_box(&s).0;
            for round in steps(id) {
                for (command, params) in &round {
                    run(&mut s, command, params.clone());
                }
                saved_once(&dir, &mut s, &format!("{what}, {round:?}"));
            }
        }
    }
}

fn theme(name: &str) -> Step {
    ("theme.apply", json!({ "theme": name }))
}

fn quick_style(id: u32, row: u32, column: u32) -> Step {
    ("shape.quick_style", json!({ "ids": [id], "row": row, "column": column }))
}

/// A Quick Style that brings a shadow, one that takes it off, another theme and none, over a hidden shadow and one that shows.
#[test]
fn a_quick_style_is_saved_over_a_shadow_that_is_said_twice() {
    for attributes in [&HIDDEN[..], &SHOWN[..]] {
        swept(attributes, &|id| {
            vec![
                vec![theme("tidepool"), quick_style(id, 6, 4)],
                vec![quick_style(id, 1, 1)],
                vec![theme("fernwood"), quick_style(id, 6, 2)],
                vec![theme("none")],
            ]
        });
        swept(attributes, &|id| {
            vec![vec![theme("tidepool")], vec![quick_style(id, 1, 1)], vec![quick_style(id, 6, 4)], vec![("edit.undo", json!({}))]]
        });
    }
}

/// A shadow with the very colour, offset and transparency that the style above says, which another program would take from there.
#[test]
fn a_shadow_as_the_style_above_says_it_is_saved() {
    for attributes in [&HIDDEN[..], &SHOWN[..]] {
        swept(attributes, &|id| {
            let shadow = |params: Value| -> Step {
                let mut params = params;
                params["ids"] = json!([id]);
                ("shape.shadow", params)
            };
            let cell = |name: &str, formula: &str| -> Step { ("sheet.set_cell", json!({ "id": id, "cell": name, "formula": formula })) };
            vec![
                vec![shadow(json!({ "color": "#808080" }))],
                vec![shadow(json!({ "on": false }))],
                vec![shadow(json!({ "on": true, "color": "#808080", "transparency": 60 }))],
                vec![cell("ShapeShdwOffsetX", "Width*0.02")],
                vec![cell("ShdwForegnd", "RGB(128,128,64+64)")],
                vec![cell("ShapeShdwType", "2")],
            ]
        });
    }
}

/// **What the file says of a hidden shadow stays where no edit touches it**: in the shape's own style after a fill, and in the common one after every edit.
#[test]
fn a_hidden_shadow_that_no_edit_touches_stays_in_the_file() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&HIDDEN, &HIDDEN, false));
    let id = the_box(&s).0;
    let above = part_of(&dir.read("a.odg"), "styles.xml");
    run(&mut s, "shape.format", json!({ "ids": [id], "fill": "#00ff00" }));
    let style = own_style(&saved_once(&dir, &mut s, "a fill"));
    assert!(HIDDEN.iter().all(|said| said.split(' ').all(|attribute| style.contains(attribute))), "{style}");
    for (command, params) in [theme("tidepool"), quick_style(id, 6, 4)] {
        run(&mut s, command, params);
    }
    let bytes = saved_once(&dir, &mut s, "a Quick Style");
    let common = |styles: &str| styles[styles.find(r#"style:name="standard""#).unwrap()..].split_once("</style:style>").unwrap().0.to_owned();
    assert_eq!(common(&part_of(&bytes, "styles.xml")), common(&above));
}

/// **Each property of a look by itself**, said by the shape's own style and by one above it, wherever that stands: a theme with a Quick Style, another Quick Style, a fill and a line of the shape's own, and no
/// theme are saved one after the other.
#[test]
fn every_property_that_is_said_twice_is_saved_after_every_edit_of_the_look() {
    for property in PROPERTIES {
        for place in [Above::Next, Above::Two, Above::Default] {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawn(property, (place, property), false));
            let id = the_box(&s).0;
            let own_look = ("shape.format", json!({ "ids": [id], "fill": "#00ff00", "line": "#112233" }));
            for round in [vec![theme("tidepool"), quick_style(id, 4, 3)], vec![quick_style(id, 1, 1)], vec![own_look], vec![theme("none")]] {
                for (command, params) in &round {
                    run(&mut s, command, params.clone());
                }
                saved_once(&dir, &mut s, &format!("{property}, {place:?}, {round:?}"));
            }
        }
    }
}
