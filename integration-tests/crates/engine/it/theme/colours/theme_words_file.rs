//! What a VSDX file says of the colour of words to a program that goes by the lists of the theme alone (`docs/commands/themes.md`): the words that DiaCraft shows in a colour that
//! reads have the number of that colour in the file, and the drawing in the session has none. **What the lists alone give is asked of the file**, with its themes as those of another program
//! ([`as_another_program_reads`]), so nothing that DiaCraft works out has a part in the answer.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, SectionKey, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::typing_target;
use diacraft_engine::formatting::{Rgb, ShapeLook, look_of};
use diacraft_render::{CellValue, read_cell, with_face_reader};
use serde_json::{Value, json};

use super::theme_text_on_fill::{PAGE, READABLE, contrast, worst_contrast};
use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::native_common::{Dir, opened};

macro_rules! galleries_of {
    ($($name:ident: $theme:literal, $unsaid:literal),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                the_whole_gallery_reads_by_the_lists($theme, $unsaid);
            }
        )*
    };
}

// The number is that of the block arrows of the lists of connectors on which black alone reads: those lists cannot say black.
galleries_of! {
    by_the_lists_of_the_file_alone_the_words_of_every_quick_style_read_on_tidepool: "tidepool", 52,
    by_the_lists_of_the_file_alone_the_words_of_every_quick_style_read_on_fernwood: "fernwood", 34,
    by_the_lists_of_the_file_alone_the_words_of_every_quick_style_read_on_cinderglow: "cinderglow", 43,
    by_the_lists_of_the_file_alone_the_words_of_every_quick_style_read_on_inkstone: "inkstone", 22,
    by_the_lists_of_the_file_alone_the_words_of_every_quick_style_read_on_plumline: "plumline", 9,
}

const WHITE: Rgb = Rgb(255, 255, 255);
const BLACK: Rgb = Rgb(0, 0, 0);

/// The dark colour of Tidepool, `dk1`.
const TIDEPOOL_DARK: Rgb = Rgb(0x14, 0x23, 0x2B);

/// A fill on which the dark colour of every theme is lost.
const DARK_FILL: &str = "#102040";

/// The cells that say the colour of words, in the order [`said`] gives them.
const CELLS: [&str; 3] = ["QuickStyleFontMatrix", "QuickStyleFontColor", "QuickStyleVariation"];

/// A shape whose words do not read by the lists of the file alone, or have another colour there: what it is, the colour that DiaCraft shows, and how far the words stand out there.
type Lost = (String, Rgb, f64);

/// A drawing with `theme` on its page.
fn themed(theme: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "theme.apply", json!({ "theme": theme }));
    s
}

/// A shape of the master on page `page` with a word on it.
fn word_on(s: &mut Session, page: u32, stencil: &str, master: &str, at: (f64, f64)) -> u32 {
    let id = id_of(&run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": page, "x": at.0, "y": at.1})));
    run(s, "shape.set_text", json!({"id": id, "page": page, "text": "Word"}));
    id
}

fn rectangle(s: &mut Session) -> u32 {
    word_on(s, 1, "basic", "rectangle", (4.0, 4.0))
}

fn fill(s: &mut Session, id: u32, colour: &str) {
    run(s, "shape.format", json!({"ids": [id], "fill": colour}));
}

fn save_as(s: &mut Session, dir: &Dir, name: &str) {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
}

/// The drawing as the file `name` holds it.
fn in_the_file(dir: &Dir, name: &str) -> Document {
    diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default()).expect("the file reads").0
}

fn place(d: &Document, page: u32, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(page), id).expect("the shape")
}

fn shape(d: &Document, page: u32, id: u32) -> &Shape {
    d.shape(&place(d, page, id)).expect("the shape")
}

/// What the shape holds of its own of each of [`CELLS`], "" for no cell.
fn said_on(d: &Document, page: u32, id: u32) -> [String; 3] {
    let held = shape(d, page, id);
    CELLS.map(|name| held.sheet.cell(name).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default())
}

fn said(d: &Document, id: u32) -> [String; 3] {
    said_on(d, 1, id)
}

fn cells(entry: &str, colour: &str, variation: &str) -> [String; 3] {
    [entry, colour, variation].map(str::to_owned)
}

fn nothing() -> [String; 3] {
    cells("", "", "")
}

/// The entry alone.
fn entry(number: &str) -> [String; 3] {
    cells(number, "", "")
}

fn looks(d: &Document, ids: &[u32]) -> Vec<ShapeLook> {
    look_of(d, 1, ids).expect("the looks")
}

fn colour(d: &Document, id: u32) -> Rgb {
    looks(d, &[id]).remove(0).color
}

/// `d` with its themes as those of another program: the lists are the same, and nobody chooses words that read.
pub(crate) fn as_another_program_reads(d: &Document) -> Document {
    let mut out = d.clone();
    for at in 0..out.themes.len() {
        let theme = out.themes.get_mut(at).expect("a theme");
        let xml = std::str::from_utf8(&theme.bytes).expect("the part is XML").replace("{D1AC4AF7-", "{11111111-");
        *theme = Arc::new(diacraft_vsdx::read_theme_part(&theme.part, xml.as_bytes()));
    }
    out
}

/// The picture of the page, as an SVG.
fn picture(d: &Document) -> String {
    let svg = diacraft_svg::export_page(&mut diacraft_render::Renderer::new(), d, 1, &diacraft_svg::SvgOptions::default()).expect("the SVG");
    String::from_utf8(svg.bytes).expect("an SVG is text")
}

/// Saves the drawing, and checks that it is as it was, that the file opened again is the same picture, and that a save of that writes the same numbers. → the drawing as the file holds it.
fn saved(s: &mut Session, dir: &Dir, ids: &[u32]) -> Document {
    let (pages, shown) = (doc(s).pages.clone(), picture(doc(s)));
    save_as(s, dir, "words.vsdx");
    assert!(doc(s).pages == pages, "the drawing in the session is as it was");
    let file = in_the_file(dir, "words.vsdx");
    let mut again = opened(&dir.path("words.vsdx"));
    assert_eq!(picture(doc(&again)), shown, "the file opened again");
    save_as(&mut again, dir, "again.vsdx");
    let twice = in_the_file(dir, "again.vsdx");
    for id in ids {
        assert_eq!(said(&twice, *id), said(&file, *id), "shape {id}, saved once more");
    }
    file
}

#[test]
fn a_dark_quick_style_says_its_white_words_in_the_file_and_not_in_the_drawing() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let id = rectangle(&mut s);
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 5, "column": 1}));
    assert_eq!(colour(doc(&s), id), WHITE);
    let file = saved(&mut s, &dir, &[id]);
    assert_eq!(said(&file, id), entry("4"));
    assert_eq!(said(doc(&s), id), nothing());
    assert_eq!(colour(&as_another_program_reads(&file), id), WHITE, "by the lists alone");
}

#[test]
fn a_fill_of_the_persons_own_decides_what_the_file_says() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let id = rectangle(&mut s);
    for (what, format, want, shown) in [
        ("a dark fill", json!({"fill": DARK_FILL}), entry("4"), WHITE),
        ("a grey on which black alone reads", json!({"fill": "#808080"}), entry("5"), BLACK),
        ("a pale fill", json!({"fill": "#FFF0C0"}), nothing(), TIDEPOOL_DARK),
        ("a hatch, which asks for no other colour", json!({"fill": DARK_FILL, "fill_pattern": 5}), nothing(), TIDEPOOL_DARK),
        ("no fill", json!({"fill": "none"}), nothing(), TIDEPOOL_DARK),
    ] {
        let mut params = format;
        params["ids"] = json!([id]);
        run(&mut s, "shape.format", params);
        let file = saved(&mut s, &dir, &[id]);
        assert_eq!((said(&file, id), colour(&as_another_program_reads(&file), id)), (want, shown), "{what}");
    }
}

/// Pure white is not in the lists of a colour set. The entry of its light colour, which does not read on this grey, is better in another program than the dark one, and changes nothing here.
#[test]
fn on_a_colour_set_pure_white_is_said_as_the_light_colour() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    run(&mut s, "theme.color_set", json!({"set": "brine_ledger"}));
    let id = rectangle(&mut s);
    fill(&mut s, id, "#757575");
    assert_eq!(colour(doc(&s), id), WHITE);
    let file = saved(&mut s, &dir, &[id]);
    assert_eq!(said(&file, id), entry("4"));
    assert_eq!(colour(&as_another_program_reads(&file), id), Rgb(0xF4, 0xEF, 0xE3));
}

#[test]
fn words_of_a_chosen_colour_ask_no_theme_and_have_no_number() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let id = rectangle(&mut s);
    fill(&mut s, id, DARK_FILL);
    run(&mut s, "text.format", json!({"ids": [id], "color": "#C04020"}));
    assert_eq!(said(&saved(&mut s, &dir, &[id]), id), nothing());
    // One run that asks the theme beside it is reason enough.
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "text.format", json!({"ids": [id], "start": 0, "end": 2, "color": "#C04020"}));
    assert_eq!(said(&saved(&mut s, &dir, &[id]), id), entry("4"));
}

#[test]
fn without_a_theme_and_on_the_theme_of_another_program_nothing_is_said() {
    let dir = Dir::new();
    let mut s = themed("none");
    let id = rectangle(&mut s);
    fill(&mut s, id, DARK_FILL);
    assert_eq!(said(&saved(&mut s, &dir, &[id]), id), nothing(), "no theme");
    let mut s = themed("tidepool");
    let id = rectangle(&mut s);
    fill(&mut s, id, DARK_FILL);
    s.edit("another program's theme", |d| {
        *d = as_another_program_reads(d);
        Ok(())
    })
    .expect("the edit");
    assert_eq!(colour(doc(&s), id), TIDEPOOL_DARK, "the lists answer");
    assert_eq!(said(&saved(&mut s, &dir, &[id]), id), nothing(), "the theme of another program");
}

/// A box with no words is asked for those that a person types on it in another program. Nobody types on a part of a group.
#[test]
fn a_dark_box_with_no_words_yet_has_its_number_and_a_wordless_part_of_a_group_has_none() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let ids: Vec<u32> = (0..3)
        .map(|k| id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.5 + 2.0 * f64::from(k), "y": 4.0}))))
        .collect();
    run(&mut s, "shape.format", json!({"ids": ids, "fill": DARK_FILL}));
    run(&mut s, "shape.set_text", json!({"id": ids[1], "text": "Word"}));
    run(&mut s, "shape.group", json!({"ids": [ids[1], ids[2]]}));
    let file = saved(&mut s, &dir, &ids);
    assert_eq!([0, 1, 2].map(|k| said(&file, ids[k])), [entry("4"), entry("4"), nothing()]);
}

/// The words of a plain group have the root style's black in their cell, which no number of the theme reaches. Those of a class ask the theme.
#[test]
fn a_group_says_the_colour_of_its_words_where_they_ask_the_theme() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let member = rectangle(&mut s);
    fill(&mut s, member, DARK_FILL);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [member]})));
    run(&mut s, "shape.set_text", json!({"id": group, "text": "Name"}));
    assert_eq!(colour(doc(&s), group), WHITE);
    let file = saved(&mut s, &dir, &[group]);
    assert_eq!((said(&file, group), said(&file, member)), (nothing(), entry("4")));

    let class = word_on(&mut s, 1, "uml-class", "uml-class.class", (4.0, 8.0));
    fill(&mut s, class, DARK_FILL);
    assert_eq!(colour(doc(&s), class), WHITE);
    let file = saved(&mut s, &dir, &[class]);
    assert_eq!(said(&file, class), entry("4"));
    // Its cell keeps the colour that the call gave last, so the call is asked again.
    s.edit("another program", |d| {
        *d = as_another_program_reads(&file);
        Ok(())
    })
    .expect("the edit");
    let answer = run(&mut s, "sheet.evaluate", json!({"id": class, "page": 1, "formula": "THEMEVAL(\"TextColor\")"}));
    assert_eq!(answer["value"], "#ffffff", "{answer}");
}

/// What the `Color` cell of the first run that the shape holds itself says: whether it has a formula of its own, and the colour beside it.
fn colour_saved(d: &Document, id: u32) -> Option<(bool, String)> {
    let section = shape(d, 1, id).sheet.section(&SectionKey::new("Character", None))?;
    let cell = section.rows.iter().next()?.cells.get("Color")?;
    Some((cell.formula.text().is_some(), cell.value.as_ref()?.text().to_owned()))
}

/// A group with words of its own holds the colour that the theme's call of its master came to, which another program would draw for ever. The file has no such cell, and the marker beside the call.
#[test]
fn a_group_goes_without_the_colour_that_its_masters_call_came_to() {
    for (stencil, master) in [("uml-class", "uml-class.class"), ("bpmn", "bpmn.task"), ("uml-component", "uml-component.component")] {
        let (dir, mut s) = (Dir::new(), themed("tidepool"));
        let id = word_on(&mut s, 1, stencil, master, (4.0, 8.0));
        let held = colour_saved(doc(&s), id);
        assert_eq!(held.as_ref().map(|(_, colour)| colour.as_str()), Some("#14232b"), "{master}");
        let of_the_master = |d: &Document| {
            let master = d.master(shape(d, 1, id).master.expect("an instance")).expect("the master");
            let cell = master.shapes.get(0)?.sheet.section(&SectionKey::new("Character", None))?.rows.iter().next()?.cells.get("Color")?.clone();
            Some((cell.formula.text()?.to_owned(), cell.value?.text().to_owned()))
        };
        assert_eq!(of_the_master(doc(&s)), Some(("THEMEVAL()".to_owned(), "#000000".to_owned())), "{master}");
        for (colour_of_fill, want, shown) in [("#FFF0C0", nothing(), TIDEPOOL_DARK), (DARK_FILL, entry("4"), WHITE)] {
            fill(&mut s, id, colour_of_fill);
            let file = saved(&mut s, &dir, &[id]);
            assert_eq!((colour_saved(&file, id), said(&file, id)), (None, want), "{master} on {colour_of_fill}");
            assert!(shape(&file, 1, id).sheet.section(&SectionKey::new("Character", None)).is_none(), "{master}: the row held nothing else");
            assert_eq!(of_the_master(&file), Some(("THEMEVAL()".to_owned(), "Themed".to_owned())), "{master}");
            assert_eq!(colour_saved(doc(&s), id), held, "{master}: the drawing in the session");
            assert_eq!(colour(&file, id), shown, "{master} on {colour_of_fill}: the drawing of the file");
        }
        // The drawing of the file goes on without it, and takes no second master for another of the same.
        let mut again = opened(&dir.path("words.vsdx"));
        let masters = doc(&again).masters.len();
        word_on(&mut again, 1, stencil, master, (4.0, 3.0));
        assert_eq!(doc(&again).masters.len(), masters, "{master}: the same master");
        let file = saved(&mut again, &dir, &[id]);
        assert_eq!((colour_saved(&file, id), said(&file, id)), (None, entry("4")), "{master}: saved after an edit");
        save_as(&mut s, &dir, "own.vsdx");
        let answer = run(&mut s, "drawing.compare", json!({"other": dir.path("own.vsdx")}));
        assert_eq!(answer["same"], true, "{master}: with its own file {answer:#}");
        let mut own = opened(&dir.path("own.vsdx"));
        save_as(&mut s, &dir, "own.diacraft");
        let answer = run(&mut own, "drawing.compare", json!({"other": dir.path("own.diacraft")}));
        assert_eq!(answer["same"], true, "{master}: the file with the drawing {answer:#}");
    }
}

/// A shape may hold no row of its own: the colour beside the call of its master is what another program would show it in.
#[test]
fn a_group_with_no_colour_of_its_own_has_the_marker_on_its_master_too() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let id = word_on(&mut s, 1, "uml-class", "uml-class.class", (4.0, 8.0));
    s.edit("no row", |d| {
        let at = place(d, 1, id).path[0] as usize;
        let page = Arc::make_mut(d.pages.get_mut(0).expect("the page"));
        let shape = Arc::make_mut(page.shapes.get_mut(at).expect("the shape"));
        Arc::make_mut(&mut shape.sheet).remove_sections(|section| section.name.as_str() == "Character");
        Ok(())
    })
    .expect("the edit");
    let beside_the_call = |d: &Document| {
        let master = d.master(shape(d, 1, id).master.expect("an instance")).expect("the master");
        let section = master.shapes.get(0).expect("the group").sheet.section(&SectionKey::new("Character", None)).expect("its words");
        section.rows.iter().next().and_then(|row| row.cells.get("Color")?.value.as_ref().map(|value| value.text().to_owned()))
    };
    let file = saved(&mut s, &dir, &[id]);
    assert_eq!((beside_the_call(doc(&s)).as_deref(), beside_the_call(&file).as_deref()), (Some("#000000"), Some("Themed")));
    assert_eq!((colour(doc(&s), id), colour(&file, id)), (TIDEPOOL_DARK, TIDEPOOL_DARK));
}

/// The keyword of a component is a member of the group, and an attribute of a class is a shape of the page that the class holds. Neither paints a fill, and both lie on the fill of the class.
#[test]
fn the_words_of_a_member_and_of_an_item_go_by_the_fill_behind_them() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let component = word_on(&mut s, 1, "uml-component", "uml-component.component", (4.0, 4.0));
    let class = word_on(&mut s, 1, "uml-class", "uml-class.class", (4.0, 8.0));
    // The parameter of a class that is no template is hidden, and so are its words.
    let is_hidden = |at: &ShapeRef| read_cell(doc(&s), &SheetRef::Shape(at.clone()), &CellAddr::direct("HideText")) == CellValue::Num(1.0);
    let has_words = |id: &u32| {
        let at = place(doc(&s), 1, *id);
        !is_hidden(&at) && with_face_reader(doc(&s), |reader| !reader.shown_runs(&at).is_empty())
    };
    let all = doc(&s).page(1).expect("the page").shapes.walk().map(|(shape, _)| shape.id).filter(|id| ![component, class].contains(id));
    let ids: Vec<u32> = all.filter(has_words).collect();
    assert!(ids.len() >= 3, "the keyword and two attributes: {ids:?}");
    let shown = |d: &Document| ids.iter().map(|id| colour(d, *id)).collect::<Vec<_>>();
    for id in [component, class] {
        fill(&mut s, id, "#FFF0C0");
    }
    assert!(shown(doc(&s)).iter().all(|shown| *shown == TIDEPOOL_DARK), "on a pale fill {:?}", shown(doc(&s)));
    for id in [component, class] {
        fill(&mut s, id, DARK_FILL);
    }
    assert!(shown(doc(&s)).iter().all(|shown| *shown == WHITE), "on a dark one {:?}", shown(doc(&s)));
    let file = saved(&mut s, &dir, &ids);
    for id in &ids {
        assert_eq!(said(&file, *id)[0], "4", "shape {id}");
    }
    assert!(ids.iter().all(|id| said(doc(&s), *id)[0] != "4"), "the drawing in the session has none");
    save_as(&mut s, &dir, "words.odg");
    assert_eq!(shown(doc(&opened(&dir.path("words.odg")))), shown(doc(&s)), "an .odg says that they follow the theme");
}

/// A row with a size or a style of the person's stays, without the colour. A colour of the person's stays too.
#[test]
fn a_row_with_more_than_the_colour_of_the_call_stays_without_it() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let id = word_on(&mut s, 1, "bpmn", "bpmn.task", (4.0, 8.0));
    run(&mut s, "text.format", json!({"ids": [id], "size": 14.0}));
    // The words stand where typing on the group goes.
    let holder = typing_target(doc(&s), 1, id);
    let file = saved(&mut s, &dir, &[holder]);
    let row =
        |d: &Document| shape(d, 1, holder).sheet.section(&SectionKey::new("Character", None)).and_then(|section| section.rows.iter().next().cloned());
    let held = row(&file).expect("the row");
    assert!(held.cells.get("Size").is_some() && held.cells.get("Color").is_none(), "{held:?}");
    run(&mut s, "text.format", json!({"ids": [id], "color": "#C04020"}));
    let file = saved(&mut s, &dir, &[holder]);
    assert_eq!(colour(&file, holder), Rgb(0xC0, 0x40, 0x20));
}

/// The two kinds of block arrow: one takes the lists of shapes, with a variation that steps white words to another colour, and one the lists of connectors, whose entries are the colour of the font
/// cell. A line stands on the paper.
#[test]
fn a_block_arrow_says_the_colour_of_its_words_by_the_list_that_answers_for_it() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let of_shapes = word_on(&mut s, 1, "arrows", "arrows.block-single", (4.0, 8.0));
    let of_connectors = word_on(&mut s, 1, "blocks", "blocks.1d-double", (4.0, 6.0));
    let coloured = word_on(&mut s, 1, "arrows", "arrows.line", (4.0, 2.0));
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 1.0}, "to": {"x": 5.0, "y": 1.0}})));
    run(&mut s, "shape.set_text", json!({"id": line, "text": "Word"}));
    for id in [of_shapes, of_connectors] {
        run(&mut s, "shape.size", json!({"ids": [id], "height": 1.0}));
        fill(&mut s, id, DARK_FILL);
        assert_eq!(colour(doc(&s), id), WHITE);
    }
    let file = saved(&mut s, &dir, &[of_shapes, of_connectors, coloured, line]);
    assert_eq!(said(&file, of_shapes), cells("4", "", "4"));
    assert_eq!(said(&file, of_connectors), cells("1", "1", ""));
    assert_eq!(said(&file, line), nothing(), "a connector, whose words are dark on the paper");
    assert_eq!(
        said(&file, coloured),
        cells("1", "0", ""),
        "an arrow whose master gives its words a colour of the variant, which does not read on the paper"
    );
    let there = as_another_program_reads(&file);
    assert_eq!([of_shapes, of_connectors].map(|id| colour(&there, id)), [WHITE, WHITE]);
    // The bit steps the words alone: the fill and the line are as they were.
    let (here, there) = (looks(doc(&s), &[of_shapes]).remove(0), looks(&there, &[of_shapes]).remove(0));
    assert_eq!((here.fill, here.line, here.weight), (there.fill, there.line, there.weight));
    for id in [of_shapes, of_connectors] {
        fill(&mut s, id, "#FFF0C0");
    }
    let file = saved(&mut s, &dir, &[of_shapes, of_connectors]);
    for id in [of_shapes, of_connectors] {
        assert_eq!(colour(&as_another_program_reads(&file), id), TIDEPOOL_DARK, "on a pale fill");
    }
}

/// The bytes of a part of a package.
fn part(bytes: &[u8], name: &str) -> Vec<u8> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).expect("a package");
    package.part(name).expect("the part").to_vec()
}

/// A file of two themed pages with a dark box on each, as DiaCraft wrote it before it said the colour of words.
fn an_older_file(dir: &Dir) -> (String, [u32; 2]) {
    let mut s = themed("tidepool");
    run(&mut s, "page.add", json!({"name": "Second"}));
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": 2}));
    let ids = [1, 2].map(|page| {
        let id = word_on(&mut s, page, "basic", "rectangle", (4.0, 4.0));
        run(&mut s, "shape.format", json!({"ids": [id], "page": page, "fill": DARK_FILL}));
        id
    });
    let bytes = diacraft_vsdx::write(doc(&s), None).expect("the drawing is written");
    (dir.write("older.vsdx", &bytes), ids)
}

#[test]
fn a_drawing_saved_with_no_edit_keeps_its_bytes_and_a_page_with_no_edit_its_part() {
    let dir = Dir::new();
    let (path, ids) = an_older_file(&dir);
    assert_eq!(said(&in_the_file(&dir, "older.vsdx"), ids[0]), nothing());
    let second = "/visio/pages/page2.xml"; // brand-ok: the part name a package gives a page
    let mut s = opened(&path);
    run(&mut s, "file.save", json!({}));
    let first_save = dir.read("older.vsdx");
    let before = part(&first_save, second);
    assert_eq!([1, 2].map(|page| said_on(&in_the_file(&dir, "older.vsdx"), page, ids[page as usize - 1])), [nothing(), nothing()], "no edit");
    run(&mut s, "shape.move", json!({"ids": [ids[0]], "page": 1, "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(said_on(&in_the_file(&dir, "older.vsdx"), 1, ids[0]), entry("4"), "the page that was edited");
    assert_eq!(part(&dir.read("older.vsdx"), second), before, "the page that was not");
    run(&mut s, "shape.move", json!({"ids": [ids[1]], "page": 2, "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save", json!({}));
    assert_eq!([1, 2].map(|page| said_on(&in_the_file(&dir, "older.vsdx"), page, ids[page as usize - 1])), [entry("4"), entry("4")]);
    // And a save with no edit since writes the same bytes.
    let last = dir.read("older.vsdx");
    run(&mut s, "file.save", json!({}));
    assert!(dir.read("older.vsdx") == last);
}

/// The colours of a set are in a master and in the theme's part, and the shapes of every page that takes the set change with them.
#[test]
fn an_edit_of_a_colour_set_reaches_the_words_of_a_page_that_no_edit_touched() {
    let dir = Dir::new();
    let nine = |accent: &str| {
        let names = ["accent1", "accent2", "accent3", "accent4", "accent5", "accent6"];
        let mut colours: serde_json::Map<String, Value> = names.iter().map(|name| ((*name).to_owned(), json!(accent))).collect();
        colours.extend([("dark", "#101010"), ("light", "#FFFFFF"), ("background", "#FFFFFF")].map(|(name, colour)| (name.to_owned(), json!(colour))));
        Value::Object(colours)
    };
    let mut s = themed("tidepool");
    run(&mut s, "theme.colors_new", json!({"name": "Ours", "colors": nine("#FFE0A0")}));
    let id = rectangle(&mut s);
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}));
    save_as(&mut s, &dir, "set.vsdx");
    assert_eq!(said(&in_the_file(&dir, "set.vsdx"), id), nothing(), "on a pale accent");
    let mut s = opened(&dir.path("set.vsdx"));
    run(&mut s, "theme.colors_edit", json!({"name": "Ours", "colors": nine(DARK_FILL)}));
    assert_eq!(colour(doc(&s), id), WHITE);
    run(&mut s, "file.save", json!({}));
    assert_eq!(said(&in_the_file(&dir, "set.vsdx"), id), entry("4"), "on a dark one");
}

#[test]
fn a_save_is_no_step_and_an_undo_after_it_finds_the_drawing_as_it_was() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let id = rectangle(&mut s);
    let before = doc(&s).pages.clone();
    fill(&mut s, id, DARK_FILL);
    let steps = run(&mut s, "document.inspect", json!({}))["history"].clone();
    save_as(&mut s, &dir, "words.vsdx");
    assert_eq!(run(&mut s, "document.inspect", json!({}))["history"], steps);
    run(&mut s, "edit.undo", json!({}));
    assert!(doc(&s).pages == before);
    run(&mut s, "file.save", json!({}));
    assert_eq!(said(&in_the_file(&dir, "words.vsdx"), id), nothing(), "the pale fill again");
    run(&mut s, "edit.redo", json!({}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(said(&in_the_file(&dir, "words.vsdx"), id), entry("4"));
}

/// A drawing that was opened from such a file holds the numbers. A later fill on which their colour does not read gets the right one, and one on which it reads keeps them.
#[test]
fn an_old_number_stays_where_its_colour_reads_and_gives_way_where_it_does_not() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let id = rectangle(&mut s);
    fill(&mut s, id, "#808080");
    save_as(&mut s, &dir, "grey.vsdx");
    for (what, colour_of_fill, want, shown) in
        [("a pale fill, on which black reads", "#FFF0C0", entry("5"), BLACK), ("a dark one, on which it does not", DARK_FILL, entry("4"), WHITE)]
    {
        let mut s = opened(&dir.path("grey.vsdx"));
        assert_eq!(said(doc(&s), id), entry("5"));
        fill(&mut s, id, colour_of_fill);
        assert_eq!(colour(doc(&s), id), shown, "{what}");
        assert_eq!(said(&saved(&mut s, &dir, &[id]), id), want, "{what}");
    }
}

#[test]
fn a_formula_in_the_cell_stays() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let id = rectangle(&mut s);
    fill(&mut s, id, DARK_FILL);
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "QuickStyleFontMatrix", "formula": "GUARD(3)"}));
    let file = saved(&mut s, &dir, &[id]);
    assert_eq!(shape(&file, 1, id).sheet.cell("QuickStyleFontMatrix").and_then(|cell| cell.formula.text()), Some("GUARD(3)"));
}

/// The numbers are for the programs that open a VSDX file: the other formats have none, and a drawing that becomes what its VSDX file reads as takes none.
#[test]
fn no_other_format_holds_the_numbers_and_a_drawing_of_an_odg_takes_none() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let id = rectangle(&mut s);
    fill(&mut s, id, DARK_FILL);
    for name in ["words.diacraft", "words.odg"] {
        save_as(&mut s, &dir, name);
        assert_eq!(said(doc(&opened(&dir.path(name))), id), nothing(), "{name}");
    }
    let mut s = opened(&dir.path("words.odg"));
    save_as(&mut s, &dir, "words.vsdx");
    assert_eq!(said(&in_the_file(&dir, "words.vsdx"), id), entry("4"));
    assert_eq!((said(doc(&s), id), colour(doc(&s), id)), (nothing(), WHITE), "the drawing that took over the file");
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(said(&in_the_file(&dir, "words.vsdx"), id), entry("4"), "saved into the file");
}

/// A shape of the master for each style of the gallery, the 42 and the 4 of the variant.
fn whole_gallery(s: &mut Session, stencil: &str, master: &str) -> Vec<u32> {
    let tiles = (1..=6).flat_map(|row| (1..=7).map(move |column| json!({"row": row, "column": column})));
    tiles
        .chain((0..4).map(|variant| json!({ "variant": variant })))
        .zip(0_u8..)
        .map(|(style, k)| {
            let id = word_on(s, 1, stencil, master, (1.0 + 2.0 * f64::from(k % 7), 10.0 - 1.4 * f64::from(k / 7)));
            let mut params = style;
            params["ids"] = json!([id]);
            run(s, "shape.quick_style", params);
            id
        })
        .collect()
}

/// The shapes `ids` that are [`Lost`] in the file that the drawing is saved in.
fn lost_by_the_lists(s: &mut Session, dir: &Dir, ids: &[u32], at: &str) -> Vec<Lost> {
    save_as(s, dir, "gallery.vsdx");
    let there = as_another_program_reads(&in_the_file(dir, "gallery.vsdx"));
    looks(doc(s), ids)
        .iter()
        .zip(looks(&there, ids))
        .zip(ids)
        .filter_map(|((here, there), id)| {
            let ratio = worst_contrast(&there).unwrap_or_else(|| contrast(there.color, PAGE));
            let words = format!("{at}: shape {id} has {:?} there and {:?} here on {:?}, {ratio:.2}:1", there.color, here.color, there.fill);
            (ratio < READABLE || there.color != here.color).then_some((words, here.color, ratio))
        })
        .collect()
}

/// The whole gallery of `theme` in each of its variants, on rectangles and on the two kinds of block arrow. `unsaid` is how many arrows of the lists of connectors keep words that do not read.
fn the_whole_gallery_reads_by_the_lists(theme: &str, unsaid: usize) {
    let (dir, mut s) = (Dir::new(), themed(theme));
    let mut ids = whole_gallery(&mut s, "basic", "rectangle");
    ids.extend(whole_gallery(&mut s, "arrows", "arrows.block-single"));
    let of_connectors = whole_gallery(&mut s, "blocks", "blocks.1d-double");
    let (mut lost, mut black) = (Vec::new(), Vec::new());
    for variant in 0..4 {
        run(&mut s, "theme.variant", json!({ "variant": variant }));
        lost.extend(lost_by_the_lists(&mut s, &dir, &ids, &format!("variant {variant}")));
        black.extend(lost_by_the_lists(&mut s, &dir, &of_connectors, &format!("variant {variant}, connectors")));
    }
    let said = |lost: &[Lost]| lost.iter().map(|(words, ..)| words.as_str()).collect::<Vec<_>>().join("\n");
    assert!(lost.is_empty(), "{} of {} shapes:\n{}", lost.len(), 4 * ids.len(), said(&lost));
    assert!(black.iter().all(|(_, here, _)| *here == BLACK), "{}", said(&black));
    assert_eq!(black.len(), unsaid, "{}", said(&black));
}

/// The ids of the list `key` of `theme.list`, of the kind `kind` where the list has kinds.
fn listed(s: &mut Session, key: &str, kind: Option<&str>) -> Vec<String> {
    let all = run(s, "theme.list", json!({}));
    let list = all[key].as_array().expect("a list").iter();
    list.filter(|one| kind.is_none_or(|kind| one["kind"] == kind)).filter_map(|one| one["id"].as_str().map(str::to_owned)).collect()
}

/// The gallery with `command` for each of `ids`, given as `param`, in each variant of the styles: how many shapes have pure white words here, which no list gives. The light colour stands in for it there,
/// a little below the contrast from which words read.
fn unsaid_with(command: &str, param: &str, ids: &[String]) -> usize {
    let (dir, mut s) = (Dir::new(), themed("fernwood"));
    let shapes = whole_gallery(&mut s, "basic", "rectangle");
    let mut lost = Vec::new();
    for id in ids {
        run(&mut s, command, json!({ param: id }));
        for styles in 0..4 {
            run(&mut s, "theme.variant", json!({ "styles": styles }));
            lost.extend(lost_by_the_lists(&mut s, &dir, &shapes, &format!("{id}, styles {styles}")));
        }
    }
    let other: Vec<&str> = lost.iter().filter(|(_, here, ratio)| *here != WHITE || *ratio < 3.8).map(|(words, ..)| words.as_str()).collect();
    assert!(other.is_empty(), "words that are not white here and light there:\n{}", other.join("\n"));
    lost.len()
}

/// The light colour of a set is no pure white. On a fill on which white reads and the light colour does not, no entry says what is shown, and the light one is said: 300 of the 4,416 tiles.
#[test]
fn on_the_colour_sets_a_few_tiles_need_a_white_that_no_list_gives() {
    let sets = listed(&mut themed("fernwood"), "color_sets", None);
    assert_eq!(sets.len(), 24);
    let (first, second) = sets.split_at(12);
    let counts = std::thread::scope(|scope| {
        let other = scope.spawn(|| unsaid_with("theme.color_set", "set", second));
        (unsaid_with("theme.color_set", "set", first), other.join().expect("the second half"))
    });
    assert_eq!(counts, (139, 161));
}

#[test]
fn with_every_scheme_of_effects_the_lists_say_the_words_of_every_tile() {
    let schemes = listed(&mut themed("fernwood"), "schemes", Some("scheme"));
    assert_eq!(schemes.len(), 12);
    assert_eq!(unsaid_with("theme.effects", "scheme", &schemes), 0);
}

/// A comparison of the drawing with its own file, whichever of the two is open, finds no change, and a change of the fill is one of the fill alone.
#[test]
fn a_comparison_with_the_saved_file_does_not_tell_the_numbers() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let id = rectangle(&mut s);
    fill(&mut s, id, DARK_FILL);
    let arrow = word_on(&mut s, 1, "blocks", "blocks.1d-double", (4.0, 7.0));
    fill(&mut s, arrow, DARK_FILL);
    for name in ["words.vsdx", "words.diacraft"] {
        save_as(&mut s, &dir, name);
    }
    let compared = |s: &mut Session, name: &str| run(s, "drawing.compare", json!({ "other": dir.path(name) }));
    assert_eq!(compared(&mut s, "words.vsdx")["same"], true, "the drawing with its file");
    let mut opened_again = opened(&dir.path("words.vsdx"));
    assert_eq!(compared(&mut opened_again, "words.diacraft")["same"], true, "the file with the drawing");
    fill(&mut s, id, "#FFF0C0");
    let answer = compared(&mut s, "words.vsdx");
    assert!(answer["same"] == false && !answer.to_string().contains("QuickStyleFont"), "{answer:#}");
    // A number that a person wrote is a change.
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "QuickStyleFontMatrix", "formula": "5"}));
    let answer = compared(&mut s, "words.diacraft");
    assert!(answer.to_string().contains("QuickStyleFontMatrix"), "{answer:#}");
}

/// A fill that takes the colour of the words would change with the number, so such a shape has none.
#[test]
fn a_shape_whose_fill_takes_the_colour_of_its_words_is_left_alone() {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let id = rectangle(&mut s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "FillForegnd", "formula": "THEMEVAL(\"TextColor\")"}));
    assert_eq!(said(&saved(&mut s, &dir, &[id]), id), nothing());
}

/// How long a save of 10,000 boxes takes, dark ones and pale ones: a new file, and an edit of one of them into it.
#[test]
#[ignore = "prints the seconds of a save"]
fn the_time_of_a_save_of_ten_thousand_shapes() {
    for colour_of_fill in [DARK_FILL, "#FFF0C0"] {
        time_a_save(colour_of_fill);
    }
}

fn time_a_save(colour_of_fill: &str) {
    let (dir, mut s) = (Dir::new(), themed("tidepool"));
    let id = rectangle(&mut s);
    fill(&mut s, id, colour_of_fill);
    s.edit("many", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).expect("the page"));
        let one = page.shapes.get(0).expect("the shape").clone();
        for id in 100..10_100 {
            page.shapes.push(Arc::new(Shape { id, ..Shape::clone(&one) }));
        }
        Ok(())
    })
    .expect("the edit");
    let mut timed = |what: &str, command: &str, params: Value| {
        let begun = std::time::Instant::now();
        run(&mut s, command, params);
        println!("TIME {colour_of_fill} {what}: {:.3} s", begun.elapsed().as_secs_f64());
    };
    timed("save as", "file.save_as", json!({ "path": dir.path("many.vsdx") }));
    timed("a move", "shape.move", json!({"ids": [100], "dx": 0.5, "dy": 0.0}));
    timed("save", "file.save", json!({}));
    timed("save with no edit", "file.save", json!({}));
}
