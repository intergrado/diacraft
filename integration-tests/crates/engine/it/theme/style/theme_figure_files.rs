//! The figure of a group under a theme in a file (`docs/commands/themes.md`): a Cube and a ribbon keep their link to the theme and their Quick Style numbers in every format as a
//! rectangle does, a file of another program is read as it is, and a drawing saved by an earlier DiaCraft looks as it did until the next theme is chosen.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Links, Owner, Resolver, Shape, ShapeRef, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, cell_f, shape_with};
use diacraft_testkit::theme::ThemeXml;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::{Dir, same_but_for_the_save_time};
use crate::{blank_session, check_session, run};

const RED: &str = "#ff0000";
const WHITE: &str = "#ffffff";

/// The scheme cells of a page that selects the theme part numbered 40.
const SELECTORS: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// The names of the styles that a shape follows for its line, its fill and its words, and its Quick Style numbers for the three.
type Theme = ([Option<String>; 3], [Option<f64>; 3]);

/// A page with a Cube, a ribbon, a rectangle and a Cube of a colour that a person chose, in this order, under Tidepool.
fn themed() -> Session {
    let mut s = blank_session();
    let ids = ["cube", "decorative.ribbon", "rectangle", "cube"].map(|master| {
        let x = 1.5 + 2.5 * f64::from(u8::try_from(doc(&s).page(1).unwrap().shapes.len()).unwrap());
        drop_shape(&mut s, master, x, 5.0)
    });
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_coloured(&mut s, &ids);
    run(&mut s, "shape.format", json!({"ids": [ids[3]], "fill": RED}));
    s
}

/// The theme gives each of the shapes a colour, so that a file that loses it is told from one that keeps it.
fn assert_coloured(s: &mut Session, ids: &[u32]) {
    let shown = run(s, "shape.formatting", json!({"ids": ids}));
    let fills: Vec<&Json> = shown["shapes"].as_array().unwrap().iter().map(|look| &look["fill"]).collect();
    assert!(fills.len() == ids.len() && fills.iter().all(|fill| fill.is_string() && **fill != json!(WHITE)), "the theme colours each: {fills:?}");
}

/// The shapes of the first page with the members of each after it, in document order.
fn all_shapes(d: &Document) -> Vec<&Shape> {
    let mut all = Vec::new();
    let mut work: Vec<&Shape> = d.first_foreground_page().unwrap().shapes.iter().map(|shape| &**shape).rev().collect();
    while let Some(shape) = work.pop() {
        all.push(shape);
        work.extend(shape.children.iter().map(|child| &**child).rev());
    }
    all
}

fn at(d: &Document, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(d.first_foreground_page().unwrap().id), id).unwrap()
}

/// What the controls show of each shape of the page: its fill, its line, the width of the line and its shadow.
fn looks(s: &mut Session) -> Vec<[Json; 4]> {
    let ids: Vec<u32> = all_shapes(doc(s)).iter().map(|shape| shape.id).collect();
    let shown = run(s, "shape.formatting", json!({"ids": ids}));
    let shapes = shown["shapes"].as_array().unwrap();
    shapes.iter().map(|look| ["fill", "line", "weight", "shadow"].map(|key| look[key].clone())).collect()
}

/// The colour and the face of the words of three shapes.
fn words_of(s: &mut Session, ids: [u32; 3]) -> [[Json; 2]; 3] {
    ids.map(|id| {
        let shown = run(s, "shape.formatting", json!({"ids": [id]}));
        ["color", "font"].map(|key| shown["shapes"][0][key].clone())
    })
}

/// The theme of each shape of the page, by its own links and numbers or its master's.
fn theme_of_each(d: &Document) -> Vec<Theme> {
    let resolver = Resolver::new(d);
    let named = |id: Option<u32>| d.styles.iter().find(|style| Some(style.id) == id).and_then(|style| style.name_u.as_deref().map(str::to_owned));
    let of = |shape: &&Shape| {
        let at = at(d, shape.id);
        let above = resolver.master_step(&at).ok().flatten().and_then(|step| d.shape(&step.shape)).map_or(Links::default(), |m| m.sheet.links);
        let own = shape.sheet.links;
        let links = [own.line.or(above.line), own.fill.or(above.fill), own.text.or(above.text)].map(named);
        let numbers = ["QuickStyleLineColor", "QuickStyleFillColor", "QuickStyleFontColor"].map(|name| {
            let found = resolver.resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name))?;
            found.value.cell?.value.as_ref()?.number()
        });
        (links, numbers)
    };
    all_shapes(d).iter().map(of).collect()
}

/// `s` saved under `name` and opened again, with the bytes of the file.
fn saved_and_opened(s: &mut Session, dir: &Dir, name: &str) -> (Session, Vec<u8>) {
    run(s, "file.save_as", json!({"path": dir.path(name)}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path(name)}));
    (back, dir.read(name))
}

/// Saved and opened they have the look, the links and the numbers they had, and the next theme reaches them as it does in the drawing that was not saved.
#[test]
fn a_cube_and_a_ribbon_keep_the_theme_in_each_file_that_keeps_themes() {
    for name in ["figures.vsdx", "figures.odg", "figures.diacraft"] {
        let mut s = themed();
        let (was, theme) = (looks(&mut s), theme_of_each(doc(&s)));
        let dir = Dir::new();
        let (mut back, _) = saved_and_opened(&mut s, &dir, name);
        assert_eq!(looks(&mut back), was, "{name}: the looks");
        assert_eq!(theme_of_each(doc(&back)), theme, "{name}: the links and the numbers");
        check_session(&back).unwrap();
        for session in [&mut s, &mut back] {
            run(session, "theme.apply", json!({"theme": "cinderglow"}));
        }
        let next = looks(&mut s);
        assert_ne!(next, was, "{name}: another theme, another look");
        assert_eq!(looks(&mut back), next, "{name}: the next theme");
    }
}

/// An `.odg` opened, given a theme and saved into the file again keeps the theme of the groups, their words' among them, and what the rectangle takes of it; and saved once more it is the same file.
#[test]
fn a_theme_put_on_an_opened_odg_is_kept_by_the_next_save() {
    let mut s = blank_session();
    let ids = ["cube", "decorative.ribbon", "rectangle"].map(|master| {
        let x = 2.0 + 3.0 * f64::from(u8::try_from(doc(&s).page(1).unwrap().shapes.len()).unwrap());
        drop_shape(&mut s, master, x, 5.0)
    });
    for id in ids {
        run(&mut s, "shape.set_text", json!({"id": id, "text": "Words"}));
    }
    let dir = Dir::new();
    let (mut opened, _) = saved_and_opened(&mut s, &dir, "plain.odg");
    run(&mut opened, "theme.apply", json!({"theme": "tidepool"}));
    // The rectangle keeps the white that the file gives it as a fill of its own.
    assert_coloured(&mut opened, &ids[..2]);
    let (themed, theme, words) = (looks(&mut opened), theme_of_each(doc(&opened)), words_of(&mut opened, ids));
    let (mut back, first) = saved_and_opened(&mut opened, &dir, "themed.odg");
    assert_eq!((looks(&mut back), theme_of_each(doc(&back)), words_of(&mut back, ids)), (themed, theme, words));
    let (_, second) = saved_and_opened(&mut back, &dir, "again.odg");
    let found = diacraft_odg::compare_content(&first, &second, &diacraft_odg::Limits::default()).unwrap();
    assert!(found.shown.iter().all(|other| other.part == "meta.xml"), "a save after no edit: {:?}", found.shown);
    for session in [&mut opened, &mut back] {
        run(session, "theme.apply", json!({"theme": "cinderglow", "variant": 1}));
    }
    assert_eq!((looks(&mut back), words_of(&mut back, ids)), (looks(&mut opened), words_of(&mut opened, ids)), "the next theme");
    check_session(&back).unwrap();
}

/// A draw.io file holds colours and no theme: the colours are the ones the page shows.
#[test]
fn a_draw_io_file_holds_the_colours_that_the_theme_gives_the_figures() {
    let mut s = themed();
    let fills = |s: &mut Session| -> Vec<Json> { looks(s).into_iter().map(|[fill, ..]| fill).filter(Json::is_string).collect() };
    let was = fills(&mut s);
    let dir = Dir::new();
    let (mut back, _) = saved_and_opened(&mut s, &dir, "figures.drawio");
    let read = fills(&mut back);
    for (what, at) in [("the Cube", 0), ("the ribbon", 3), ("the rectangle", 5), ("the red Cube", 6)] {
        assert!(was[at] != json!(WHITE) && read.contains(&was[at]), "{what} is {}, and the file gives {read:?}", was[at]);
    }
}

/// Opened and saved again, a file is what it was.
#[test]
fn a_file_with_themed_figures_opened_and_saved_again_is_the_same() {
    let dir = Dir::new();
    let (mut back, first) = saved_and_opened(&mut themed(), &dir, "first.vsdx");
    let before = doc(&back).clone();
    let (again, second) = saved_and_opened(&mut back, &dir, "second.vsdx");
    same_but_for_the_save_time(&first, &second);
    assert_eq!(doc(&again).page(1), before.page(1), "the page");
    assert_eq!(doc(&again).masters, before.masters, "the masters");
}

// ---- a file of another program ---------------------------------------------------------------------------------------------------

/// A page of the theme part 40 with one group that asks the theme for its fill by a call of its own and whose member is a shade of it, as a file of another program writes them.
fn of_another_program() -> Vec<u8> {
    let frame = |width: &str| {
        [("PinX", "3"), ("PinY", "3"), ("Width", width), ("Height", "1"), ("LocPinX", "0"), ("LocPinY", "0")]
            .map(|(name, value)| cell(name, value))
            .concat()
    };
    let figure = |width: f64| {
        let row = |kind: &str, ix: u32, x: f64, y: f64| {
            format!(r#"<Row T="{kind}" IX="{ix}">{}{}</Row>"#, cell("X", &x.to_string()), cell("Y", &y.to_string()))
        };
        let rows = [("MoveTo", 0.0, 0.0), ("LineTo", width, 0.0), ("LineTo", width, 1.0), ("LineTo", 0.0, 1.0), ("LineTo", 0.0, 0.0)];
        let rows: String = (1..).zip(rows).map(|(ix, (kind, x, y))| row(kind, ix, x, y)).collect();
        format!(r#"<Section N="Geometry" IX="0">{}{rows}</Section>"#, cell("NoFill", "0"))
    };
    let member =
        [frame("1"), cell_f("FillForegnd", "#1a334d", "GUARD(SHADE(Sheet.5!FillForegnd,40))"), cell("FillPattern", "1"), figure(1.0)].concat();
    let group = [
        frame("2"),
        cell("QuickStyleFillColor", "2"),
        cell("QuickStyleFillMatrix", "1"),
        cell_f("FillForegnd", "#204060", "THEMEVAL(\"FillColor\",1)"),
        cell("FillPattern", "1"),
        figure(2.0),
        format!("<Shapes>{}</Shapes>", shape_with(6, "", &member)),
    ];
    let sheet = [cell("PageWidth", "11"), cell("PageHeight", "8.5")].concat() + &SELECTORS.map(|name| cell(name, "40")).concat();
    let page = PageSpec::new(1, "File").sheet(&sheet).shapes(&shape_with(5, r#" Type="Group""#, &group.concat()));
    VsdxBuilder::new().theme(ThemeXml::default().xml().as_bytes()).page(page).build()
}

/// A group of another program that asks the theme already is read as the file has it, and a save after no edit is the same file.
#[test]
fn a_group_of_another_program_that_holds_the_call_is_read_as_it_is() {
    let dir = Dir::new();
    let path = dir.write("another.vsdx", &of_another_program());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let held = |s: &Session, id: u32| {
        let cell = doc(s).shape(&at(doc(s), id)).unwrap().sheet.cell("FillForegnd").cloned().unwrap();
        (cell.formula.text().map(str::to_owned), cell.value.as_ref().map(|value| value.text().to_ascii_lowercase()))
    };
    let formula = |text: &str| Some(text.to_owned());
    assert_eq!(held(&s, 5), (formula("THEMEVAL(\"FillColor\",1)"), formula("#204060")));
    assert_eq!(held(&s, 6), (formula("GUARD(SHADE(Sheet.5!FillForegnd,40))"), formula("#1a334d")));
    let (_, again) = saved_and_opened(&mut s, &dir, "again.vsdx");
    // The properties of the file name the program and the time of the save.
    let found = diacraft_vsdx::compare_content(&dir.read("another.vsdx"), &again, &diacraft_vsdx::Limits::default()).unwrap();
    assert!(found.shown.iter().all(|other| other.part.starts_with("/docProps/")), "{:?}", found.shown);
    assert_eq!(usize::try_from(found.count).unwrap(), found.shown.len(), "each is shown");
    // The next theme answers the call that the group holds, and the member's shade follows it.
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let (group, member) = (held(&s, 5), held(&s, 6));
    assert_eq!(group, (formula("THEMEVAL(\"FillColor\",1)"), formula("#1f8ca8")), "the call stays, and gives the theme's first accent");
    assert_eq!(member.0, formula("GUARD(SHADE(Sheet.5!FillForegnd,40))"));
    assert_ne!(member.1, formula("#1a334d"), "the shade follows");
    check_session(&s).unwrap();
}

// ---- a drawing of an earlier DiaCraft --------------------------------------------------------------------------------------------

/// The drawing as an earlier DiaCraft left it under a theme: the masters' groups follow no style, a Cube's faces are a tint and a shade with no guard, and nothing says that a shade stays plain.
fn as_an_earlier_one_left_it(d: &Document) -> Document {
    let mut old = d.clone();
    let faces = ["TINT(Sheet.5!FillForegnd,60)", "SHADE(Sheet.5!FillForegnd,25)"];
    for k in 0..old.masters.len() {
        let master = Arc::make_mut(old.masters.get_mut(k).unwrap());
        let cube = master.name_u.as_deref() == Some("Cube");
        let group = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        if group.children.is_empty() {
            continue;
        }
        Arc::make_mut(&mut group.sheet).links = Links { line: Some(0), fill: Some(0), text: Some(0) };
        let reads_the_group = |formula: &str| formula.contains(&format!("Sheet.{}!FillForegnd", group.id));
        for (n, face) in (0..group.children.len()).zip(faces.iter().cycle()) {
            let member = Arc::make_mut(group.children.get_mut(n).unwrap());
            let shade = member.sheet.cell("FillForegnd").and_then(|cell| cell.formula.text()).is_some_and(reads_the_group);
            assert!(shade, "a member that is a shade of its group");
            let sheet = Arc::make_mut(&mut member.sheet);
            sheet.remove_cell(&CellAddr::direct("FillGradientEnabled"));
            if cube {
                let formula = face.replace("Sheet.5", &format!("Sheet.{}", group.id));
                sheet.set_cell(&CellAddr::direct("FillForegnd"), Cell::with_formula(&formula, Some(Value::from_text(WHITE)))).unwrap();
            }
        }
    }
    old
}

/// An earlier drawing opens as it was saved, white under its theme, and stays so while other things are done to it, a variant among them, which has no shape begin to follow the theme. The next
/// theme that is chosen colours it, the one it has too.
#[test]
fn a_drawing_of_an_earlier_one_looks_as_it_did_until_the_next_theme_is_chosen() {
    let drawing = || {
        let mut s = blank_session();
        let ids = [("cube", 2.0), ("decorative.ribbon", 5.0), ("rectangle", 8.0)].map(|(master, x)| drop_shape(&mut s, master, x, 5.0));
        run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
        (s, ids)
    };
    let ((mut s, ids), (mut made_now, _)) = (drawing(), drawing());
    let old = as_an_earlier_one_left_it(doc(&s));
    s.edit("test: an earlier drawing", |d| {
        *d = old;
        Ok(())
    })
    .unwrap();
    let fill_of = |s: &mut Session, id: u32| run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0]["fill"].clone();
    assert_eq!([ids[0], ids[1]].map(|id| fill_of(&mut s, id)), [json!(WHITE), json!(WHITE)], "an earlier theme passed over them");

    let dir = Dir::new();
    let (mut back, first) = saved_and_opened(&mut s, &dir, "earlier.vsdx");
    let page = doc(&back).page(1).cloned();
    assert_eq!([ids[0], ids[1]].map(|id| fill_of(&mut back, id)), [json!(WHITE), json!(WHITE)], "opened");
    let (_, second) = saved_and_opened(&mut back, &dir, "again.vsdx");
    same_but_for_the_save_time(&first, &second);
    run(&mut back, "shape.move", json!({"ids": [ids[2]], "dx": 0.5, "dy": 0.0}));
    assert_eq!([ids[0], ids[1]].map(|id| fill_of(&mut back, id)), [json!(WHITE), json!(WHITE)], "another command");
    run(&mut back, "edit.undo", json!({}));
    assert_eq!(doc(&back).page(1).cloned(), page);
    run(&mut back, "theme.variant", json!({"colors": 1, "styles": 0}));
    assert_eq!([ids[0], ids[1]].map(|id| fill_of(&mut back, id)), [json!(WHITE), json!(WHITE)], "a variant");

    for params in [json!({"theme": "tidepool"}), json!({"theme": "cinderglow", "variant": 1})] {
        run(&mut made_now, "theme.apply", params.clone());
        let mut next = Session::isolated();
        run(&mut next, "file.open", json!({"path": dir.path("earlier.vsdx")}));
        run(&mut next, "theme.apply", params.clone());
        let fills = ids.map(|id| fill_of(&mut next, id));
        assert_eq!(fills, ids.map(|id| fill_of(&mut made_now, id)), "{params}: the colours of a drawing made now");
        assert!(!fills.contains(&json!(WHITE)), "{params}: {fills:?}");
        check_session(&next).unwrap();
    }
}
