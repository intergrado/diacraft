//! **A shadow that a shape takes from its page, its master or its style sheet is in the `.odg` after a save into the file, too**: when what gives it
//! changes, the markup of each shape that follows says the shadow it shows now, for the programs that read nothing else, and no such shape gets a shadow cell of its own.

use diacraft_odg::Say;
use std::sync::Arc;

use diacraft_doc::{Links, Master, Shape, ShapeList, Sheet, Style};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::alt_text::alt_text_files::{first_page, reopened};
use crate::draw::data::hyperlinks::edit_shape;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::io::formats::odgfile::odg_file::{refused, save, save_loose};
use crate::io::formats::odgfile::odg_shadow::{attr, inches, opened_quietly, put, saved, start_tag};
use crate::support::odg_build::{Dir, Drawing, content_of, rect_on};
use crate::{blank_session, run};

const MASTER: u32 = 7;
const STYLE: u32 = 9;

/// The shapes of the drawing, by what gives each its shadow: itself, its master, the style sheet it was drawn on, and nothing.
const NAMES: [&str; 4] = ["own", "master", "style", "plain"];

/// The cells an `.odg`'s shadow markup stands for.
const CELLS: [&str; 6] = ["ShdwPattern", "ShapeShdwType", "ShdwForegnd", "ShdwForegndTrans", "ShapeShdwOffsetX", "ShapeShdwOffsetY"];

/// A shadow of the page's default type, which is drawn at the page's offsets.
const FOLLOWED: [(&str, &str); 4] = [("ShdwPattern", "1"), ("ShapeShdwType", "0"), ("ShdwForegnd", "#102030"), ("ShdwForegndTrans", "0.4")];

/// A shadow with a type and offsets of its own.
const WHOLE: [(&str, &str); 6] = [
    ("ShdwPattern", "1"),
    ("ShapeShdwType", "1"),
    ("ShdwForegnd", "#405060"),
    ("ShdwForegndTrans", "0.2"),
    ("ShapeShdwOffsetX", "0.3"),
    ("ShapeShdwOffsetY", "-0.3"),
];

/// The page's shadow: an outer one, 0.1 in to the right and 0.1 in down.
const OF_THE_PAGE: [(&str, &str); 3] = [("ShdwType", "1"), ("ShdwOffsetX", "0.1"), ("ShdwOffsetY", "-0.1")];

/// The drawing of [`NAMES`] saved as an `.odg`: the folder, the path and the session that made it.
fn made() -> (Dir, String, Session) {
    let mut s = blank_session();
    s.edit("test: what gives a shadow", |d| {
        let mut shape = Shape::new(1);
        put(Arc::make_mut(&mut shape.sheet), &FOLLOWED);
        let name = |text: &str| Some(Arc::from(text));
        d.add_master(Master {
            id: MASTER,
            name: name("Shadow master"),
            name_u: name("Shadow master"),
            shapes: ShapeList::from_vec(vec![Arc::new(shape)]),
            ..Master::default()
        })
        .unwrap();
        let mut sheet = Sheet { links: links_to(0), ..Sheet::default() };
        put(&mut sheet, &FOLLOWED);
        d.add_style(Style { id: STYLE, name: name("Shadow sheet"), name_u: name("Shadow sheet"), sheet: Arc::new(sheet), ..Style::default() })
            .unwrap();
        put(Arc::make_mut(&mut Arc::make_mut(d.pages.get_mut(0).unwrap()).sheet), &OF_THE_PAGE);
        Ok(())
    })
    .unwrap();
    for (name, x) in NAMES.iter().zip([2.0, 4.5, 7.0, 9.5]) {
        let id = drop_shape(&mut s, "rectangle", x, 4.0);
        edit_shape(&mut s, id, |shape| {
            (shape.name, shape.name_u) = (Some(Arc::from(*name)), Some(Arc::from(*name)));
            match *name {
                "own" => put(Arc::make_mut(&mut shape.sheet), &WHOLE),
                "master" => (shape.master, shape.master_shape) = (Some(MASTER), Some(1)),
                "style" => Arc::make_mut(&mut shape.sheet).links.fill = Some(STYLE),
                _ => {}
            }
        });
    }
    let dir = Dir::new();
    let path = saved(&mut s, &dir, "shadows.odg");
    (dir, path, s)
}

/// The three links of a sheet to the style sheet `style`.
fn links_to(style: u32) -> Links {
    Links { line: Some(style), fill: Some(style), text: Some(style) }
}

/// The shape called `name` of the first page that is not a background, at any depth.
fn shape_called<'d>(shapes: &'d ShapeList, name: &str) -> Option<&'d Shape> {
    shapes.iter().find_map(|shape| if shape.name.as_deref() == Some(name) { Some(&**shape) } else { shape_called(&shape.children, name) })
}

fn named<'s>(s: &'s Session, name: &str) -> &'s Shape {
    let page = doc(s).pages.iter().find(|page| !page.background).unwrap();
    shape_called(&page.shapes, name).unwrap_or_else(|| panic!("no shape {name}"))
}

/// The shadow cells each shape of the file at `path` holds itself, by the shape's name.
fn own_cells(path: &str) -> Vec<(&'static str, Vec<(&'static str, String)>)> {
    let s = opened_quietly(path);
    let held = |name: &str| {
        let cells = &named(&s, name).sheet.cells;
        CELLS.iter().filter_map(|cell| Some((*cell, cells.get(*cell)?.value.as_ref()?.text().to_owned()))).collect()
    };
    NAMES.iter().map(|name| (*name, held(name))).collect()
}

/// The start tag of the graphic properties of the style that the shape called `name` has in the file at `path`: empty for a style with none.
pub(crate) fn graphics_of(path: &str, name: &str) -> String {
    let content = content_of(&std::fs::read(path).unwrap());
    let at = content.find(&format!(" draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no element {name}: {content}"));
    let element = start_tag(&content[content[..at].rfind('<').expect("an element")..]);
    let style = attr(element, "draw:style-name").expect("a styled shape");
    let rest = &content[content.find(&format!("style:name=\"{style}\"")).expect("the style")..];
    let rest = &rest[..rest.find("</style:style>").unwrap_or(rest.len())];
    rest.find("<style:graphic-properties").map(|from| start_tag(&rest[from..]).to_owned()).unwrap_or_default()
}

/// What the file at `path` says of each shape, by [`NAMES`].
fn markup(path: &str) -> [String; 4] {
    NAMES.map(|name| graphics_of(path, name))
}

/// What the file says of the shadow of the shape called `name`: `draw:shadow`, the colour and the offsets in inches, to the right and down.
fn shadow_of(path: &str, name: &str) -> (Option<String>, Option<String>, Option<(f64, f64)>) {
    let tag = graphics_of(path, name);
    let offset = |axis: &str| attr(&tag, &format!("draw:shadow-offset-{axis}")).map(|text| (inches(&text) * 1000.0).round() / 1000.0);
    (attr(&tag, "draw:shadow"), attr(&tag, "draw:shadow-color").map(|c| c.to_ascii_lowercase()), offset("x").zip(offset("y")))
}

/// A shadow in the file: `shown` as `draw:shadow` says, in `colour`, `x` in to the right and `y` in down.
fn a_shadow(shown: &str, colour: &str, x: f64, y: f64) -> (Option<String>, Option<String>, Option<(f64, f64)>) {
    (Some(shown.to_owned()), Some(colour.to_owned()), Some((x, y)))
}

/// The cell `cell` of the sheet that `sheet` names set to `formula`, as the ShapeSheet window does.
fn set(s: &mut Session, sheet: Json, cell: &str, formula: &str) {
    let mut params = sheet;
    params["cell"] = json!(cell);
    params["formula"] = json!(formula);
    assert_eq!(run(s, "sheet.set_cell", params.clone())["changed"], true, "{params}");
}

fn set_on_page(s: &mut Session, cell: &str, formula: &str) {
    let page = first_page(s);
    set(s, json!({ "page": page }), cell, formula);
}

/// The kind and the offset of the shadow the shape called `name` of the file at `path` shows in DiaCraft, `Null` for none.
fn shown(path: &str, name: &str) -> Json {
    let mut s = opened_quietly(path);
    let (page, id) = (first_page(&s), named(&s, name).id);
    run(&mut s, "shape.formatting", json!({ "ids": [id], "page": page }))["shapes"][0]["shadow"].clone()
}

/// Each of the two sessions a drawing is saved from again: the one that made the file, and one that opened it.
fn in_both_sessions(case: impl Fn(&str, &mut Session, &str)) {
    let (_dir, path, mut s) = made();
    case(&path, &mut s, "the session that made the file");
    let (_dir, path, _) = made();
    case(&path, &mut opened_quietly(&path), "a session that opened it");
}

// ---- the page, a master and a style sheet -----------------------------------------------------------------------------------------------

/// **The page's shadow offset** is where the shadows of its default type are: the markup of the two shapes that take it says the new one, and the shadow a shape holds itself is as it was.
#[test]
fn a_changed_offset_of_the_page_is_in_the_markup_of_the_shapes_that_take_it() {
    in_both_sessions(|path, s, which| {
        let (before, held) = (markup(path), own_cells(path));
        assert_eq!(shadow_of(path, "master"), a_shadow("visible", "#102030", 0.1, 0.1), "{which}: the drawing");
        set_on_page(s, "ShdwOffsetX", "0.2 in");
        save_loose(s);
        for name in ["master", "style"] {
            assert_eq!(shadow_of(path, name), a_shadow("visible", "#102030", 0.2, 0.1), "{which}: {name}");
        }
        let after = markup(path);
        assert_eq!((&after[0], &after[3]), (&before[0], &before[3]), "{which}: the shape with a shadow of its own, and the one with none");
        assert_eq!(own_cells(path), held, "{which}: no shape holds a shadow cell it did not hold");
        assert_eq!(save_loose(s)["edited"], false, "{which}: a second save is no edit");
        // And once more, in the same session.
        set_on_page(s, "ShdwOffsetX", "0.4 in");
        save_loose(s);
        assert_eq!(shadow_of(path, "master"), a_shadow("visible", "#102030", 0.4, 0.1), "{which}: the second change");
        assert_eq!(save_loose(s)["edited"], false, "{which}: after it");
    });
}

/// The check of the save finds nothing to say, and a drawing opened from the file is saved again with no edit.
#[test]
fn the_save_of_a_changed_default_is_clean_and_an_opened_drawing_is_unedited() {
    let (_dir, path, _) = made();
    let mut s = opened_quietly(&path);
    assert_eq!(save(&mut s)["edited"], false, "nothing was edited");
    set_on_page(&mut s, "ShdwOffsetY", "-0.3 in");
    assert_eq!(save(&mut s)["edited"], true);
    assert_eq!(save(&mut opened_quietly(&path))["edited"], false);
}

/// **A master's shadow in another colour** is in the markup of its instances alone.
#[test]
fn a_changed_colour_of_a_master_s_shadow_is_in_the_markup_of_its_shapes_alone() {
    in_both_sessions(|path, s, which| {
        let (before, held) = (markup(path), own_cells(path));
        set(s, json!({ "master": MASTER, "id": 1 }), "ShdwForegnd", "RGB(170,0,0)");
        save_loose(s);
        assert_eq!(shadow_of(path, "master"), a_shadow("visible", "#aa0000", 0.1, 0.1), "{which}");
        let after = markup(path);
        assert_eq!((&after[0], &after[2..]), (&before[0], &before[2..]), "{which}: every other shape");
        assert_eq!(own_cells(path), held, "{which}");
        assert_eq!(save_loose(s)["edited"], false, "{which}: a second save is no edit");
    });
}

/// A master whose shadow is turned off leaves none in the markup, and what the file said of its colour goes when the master gives none any more.
#[test]
fn a_master_s_shadow_turned_off_is_hidden_and_a_cell_it_gives_no_more_goes() {
    let (_dir, path, _) = made();
    let mut s = opened_quietly(&path);
    s.edit("test: a master that gives no colour", |d| {
        let master = d.masters.iter().position(|master| master.id == MASTER).unwrap();
        let shape = Arc::make_mut(Arc::make_mut(d.masters.get_mut(master).unwrap()).shapes.get_mut(0).unwrap());
        Arc::make_mut(&mut shape.sheet).cells.remove("ShdwForegnd");
        Ok(())
    })
    .unwrap();
    save(&mut s);
    assert_eq!(shadow_of(&path, "master"), (Some("visible".to_owned()), None, Some((0.1, 0.1))), "the colour is no longer the master's");
    set(&mut s, json!({ "master": MASTER, "id": 1 }), "ShdwPattern", "0");
    save(&mut s);
    assert_eq!(shadow_of(&path, "master").0.as_deref(), Some("hidden"));
    assert_eq!(shown(&path, "master"), Json::Null);
    assert_eq!(own_cells(&path)[1], ("master", Vec::new()), "the shape still follows its master");
}

/// **A style sheet**: a shape that is given one says the shadow it gives, says it is hidden once the style sheet turns it off, and says it again. The style sheet is an empty common style in the
/// file, so no other program finds its shadow there.
#[test]
fn a_style_sheet_s_shadow_turned_off_and_on_is_in_the_markup_of_the_shape_that_names_it() {
    let (_dir, path, _) = made();
    let mut s = opened_quietly(&path);
    let (page, at) = {
        let page = doc(&s).pages.iter().position(|page| !page.background).unwrap();
        (page, doc(&s).pages.get(page).unwrap().shapes.iter().position(|shape| shape.name.as_deref() == Some("plain")).unwrap())
    };
    s.edit("test: a shape given a style sheet", |d| {
        let page = Arc::make_mut(d.pages.get_mut(page).unwrap());
        Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet).links = links_to(STYLE);
        Ok(())
    })
    .unwrap();
    save(&mut s);
    assert_eq!(shadow_of(&path, "plain"), a_shadow("visible", "#102030", 0.1, 0.1), "the shape says the shadow it was given");
    let follows = |path: &str| {
        let opened = opened_quietly(path);
        let shape = named(&opened, "plain");
        assert_eq!(shape.sheet.links.fill, Some(STYLE));
        assert_eq!(own_cells(path)[3], ("plain", Vec::new()), "the shape holds no shadow cell");
    };
    follows(&path);
    let given = markup(&path);
    for opened in [false, true] {
        if opened {
            s = opened_quietly(&path);
        }
        set(&mut s, json!({ "style": STYLE }), "ShdwPattern", "0");
        save(&mut s);
        assert_eq!(shadow_of(&path, "plain").0.as_deref(), Some("hidden"), "opened {opened}");
        assert_eq!(markup(&path)[..3], given[..3], "opened {opened}: every other shape");
        assert_eq!(shown(&path, "plain"), Json::Null);
        follows(&path);
        set(&mut s, json!({ "style": STYLE }), "ShdwPattern", "1");
        save(&mut s);
        assert_eq!(shadow_of(&path, "plain"), a_shadow("visible", "#102030", 0.1, 0.1), "opened {opened}");
        follows(&path);
        assert_eq!(save(&mut s)["edited"], false, "opened {opened}: a second save is no edit");
    }
}

/// The page's type made inner hides the shadows of that type, since ODF has no inner shadow, and DiaCraft opens the file with inner ones.
#[test]
fn a_page_whose_shadows_become_inner_hides_those_that_take_its_type() {
    in_both_sessions(|path, s, which| {
        let before = markup(path);
        set_on_page(s, "ShdwType", "3");
        save_loose(s);
        for name in ["master", "style"] {
            assert_eq!(shadow_of(path, name).0.as_deref(), Some("hidden"), "{which}: {name}");
            assert_eq!(shown(path, name)["kind"], json!(3), "{which}: {name}");
        }
        assert_eq!(markup(path)[0], before[0], "{which}: a shadow of its own type");
    });
}

/// A member of a group follows its page as a shape beside it does.
#[test]
fn a_member_of_a_group_says_the_page_s_new_offset() {
    let (_dir, path, _) = made();
    let mut s = opened_quietly(&path);
    let page = first_page(&s);
    let ids = [named(&s, "master").id, named(&s, "plain").id];
    run(&mut s, "shape.group", json!({ "page": page, "ids": ids }));
    save(&mut s);
    set_on_page(&mut s, "ShdwOffsetX", "0.25 in");
    save(&mut s);
    assert_eq!(shadow_of(&path, "master"), a_shadow("visible", "#102030", 0.25, 0.1));
    assert_eq!(own_cells(&path)[1], ("master", Vec::new()));
}

// ---- the other ways of saving -----------------------------------------------------------------------------------------------------------

/// **An `.odg` written from a `.diacraft` file** says the shadow each shape shows too: what the first file said of a shape that follows another sheet is not written again, and the shape goes on
/// following.
#[test]
fn a_changed_default_is_in_an_odg_written_from_a_diacraft_file() {
    let (dir, path, _) = made();
    let held = own_cells(&path);
    for (offset, x) in [(None, 0.1), (Some("0.2 in"), 0.2)] {
        let mut s = opened_quietly(&path);
        if let Some(offset) = offset {
            set_on_page(&mut s, "ShdwOffsetX", offset);
        }
        let kept = saved(&mut s, &dir, "kept.diacraft");
        let copy = saved(&mut reopened(&kept), &dir, "copy.odg");
        for name in ["master", "style"] {
            assert_eq!(shadow_of(&copy, name), a_shadow("visible", "#102030", x, 0.1), "{offset:?}: {name}");
        }
        assert_eq!(shadow_of(&copy, "own"), a_shadow("visible", "#405060", 0.3, 0.3), "{offset:?}");
        assert_eq!(own_cells(&copy), held, "{offset:?}: no shape holds a shadow cell it did not hold");
    }
}

/// **A flat drawing has no place for a page's shadow cells or a style sheet's changed ones**: the save is refused in words, and nothing is written.
#[test]
fn a_flat_drawing_refuses_a_changed_default_and_writes_nothing() {
    let drawing = Drawing::new()
        .common(r##"<style:style style:name="Look" style:family="graphic"><style:graphic-properties draw:shadow="visible" draw:shadow-color="#808080"/></style:style>"##);
    let drawing = drawing.page(&rect_on("gr1", "Box", (2.0, 2.0, 4.0, 3.0), ""));
    let dir = Dir::new();
    let path = dir.write("flat.fodg", &drawing.flat_bytes());
    let mut s = reopened(&path);
    set_on_page(&mut s, "ShdwOffsetX", "0.2 in");
    let words = refused(&mut s);
    assert!(words.contains(Say::Flat.words()), "{words}");

    let mut s = reopened(&path);
    let look = doc(&s).styles.iter().find(|style| style.name_u.as_deref() == Some("Look")).expect("the style sheet").id;
    set(&mut s, json!({ "style": look }), "ShdwPattern", "0");
    let words = refused(&mut s);
    assert!(words.contains(Say::Flat.words()), "{words}");
    assert_eq!(dir.read("flat.fodg"), drawing.flat_bytes(), "the file is as it was");
}
