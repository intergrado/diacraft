//! Words on DiaCraft's own themes read at 4.5 to 1 whatever a person picks: with each colour set, each Quick Style, each scheme of effects and a colour
//! set of their own, on a fill of the shape's own, beside a figure, and in a drawing that holds a theme part with other lists. The colour is worked out: no file is changed by it.
//!
//! The variants of the themes and the masters of the templates are in `theme_text_on_fill.rs`, whose measure of what words stand on these tests share.

use std::sync::Arc;

use diacraft_doc::{CellAddr, FormulaSlot, Resolver, RowKey, SheetRef, Theme};
use diacraft_engine::Session;
use diacraft_engine::formatting::{Rgb, ShapeLook, look_of};
use serde_json::{Value, json};

use super::theme_text_on_fill::{
    PAGE, READABLE, THEMES, block_off_the_box, contrast, in_its_own_fill, one_of_each_style, seen_contrast, worst_contrast,
};
use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::native_common::{Dir, PINNED};

macro_rules! tiles_of {
    ($($name:ident: $theme:literal),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                every_tile_reads($theme);
            }
        )*
    };
}

tiles_of! {
    the_words_read_with_every_tile_of_the_quick_styles_on_tidepool: "tidepool",
    the_words_read_with_every_tile_of_the_quick_styles_on_fernwood: "fernwood",
    the_words_read_with_every_tile_of_the_quick_styles_on_cinderglow: "cinderglow",
    the_words_read_with_every_tile_of_the_quick_styles_on_inkstone: "inkstone",
    the_words_read_with_every_tile_of_the_quick_styles_on_plumline: "plumline",
}

/// The dark colour of Fernwood, `dk1`.
const FERNWOOD_DARK: Rgb = Rgb(0x1E, 0x2A, 0x20);
const WHITE: Rgb = Rgb(255, 255, 255);

/// The words' font entry of the four styles of each of the four style variants, as the lists were before the words of each were picked for their fill.
const OLD_WORDS: [[u32; 4]; 4] = [[1, 4, 3, 1], [3, 4, 3, 1], [1, 1, 1, 3], [1, 4, 3, 1]];

/// The stencils whose masters put their words beside a figure, and the arrows.
const BESIDE: [&str; 6] = ["cloud-databases", "legend", "uml-class", "uml-component", "uml-deployment", "arrows"];

fn looks(s: &Session, ids: &[u32]) -> Vec<ShapeLook> {
    look_of(doc(s), 1, ids).expect("the looks")
}

fn look(s: &Session, id: u32) -> ShapeLook {
    looks(s, &[id]).remove(0)
}

/// The shapes whose words do not read on what they stand on, each said with `at`.
fn unreadable(s: &Session, ids: &[u32], at: &str) -> Vec<String> {
    looks(s, ids)
        .iter()
        .zip(ids)
        .filter_map(|(look, id)| {
            let ratio = worst_contrast(look).unwrap_or_else(|| contrast(look.color, PAGE));
            (in_its_own_fill(look) || ratio < READABLE).then(|| format!("{at}: shape {id} has {:?} on {:?}, {ratio:.2}:1", look.color, look.fill))
        })
        .collect()
}

fn all_read(found: &[String], places: usize) {
    assert!(places > 0 && found.is_empty(), "{} of {places} places draw words that cannot be read:\n{}", found.len(), found.join("\n"));
}

/// A drawing with `theme` and the shapes of the masters `masters` of the stencil `stencil`, a word on each.
fn with_masters(theme: &str, stencil: &str, masters: &[&str]) -> (Session, Vec<u32>) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "theme.apply", json!({ "theme": theme }));
    let ids = masters
        .iter()
        .zip(0_u8..)
        .map(|(master, k)| {
            let x = 1.5 + 2.0 * f64::from(k);
            let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": x, "y": 4.0})));
            run(&mut s, "shape.set_text", json!({"id": id, "text": "Word"}));
            id
        })
        .collect();
    (s, ids)
}

fn process_on(theme: &str) -> (Session, u32) {
    let (s, ids) = with_masters(theme, "flowchart", &["process"]);
    (s, ids[0])
}

fn ids_of(listed: &Value) -> Vec<String> {
    listed.as_array().expect("a list").iter().filter_map(|item| item["id"].as_str().map(str::to_owned)).collect()
}

#[test]
fn with_each_of_the_colour_sets_the_words_of_each_quick_style_read() {
    let (mut s, ids) = one_of_each_style("fernwood");
    let sets = ids_of(&run(&mut s, "theme.list", json!({}))["color_sets"]);
    assert_eq!(sets.len(), 24, "{sets:?}");
    let mut found = Vec::new();
    for set in &sets {
        run(&mut s, "theme.color_set", json!({ "set": set }));
        for styles in 0..4 {
            run(&mut s, "theme.variant", json!({ "styles": styles }));
            found.extend(unreadable(&s, &ids, &format!("{set}, styles {styles}")));
        }
    }
    all_read(&found, sets.len() * 4 * ids.len());
}

#[test]
fn with_each_scheme_of_effects_the_words_of_each_quick_style_read() {
    let (mut s, ids) = one_of_each_style("fernwood");
    let listed = run(&mut s, "theme.list", json!({}));
    let schemes: Vec<String> = listed["schemes"]
        .as_array()
        .expect("the schemes")
        .iter()
        .filter(|x| x["kind"] == "scheme")
        .filter_map(|x| x["id"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(schemes.len(), 12, "{schemes:?}");
    let mut found = Vec::new();
    for scheme in &schemes {
        run(&mut s, "theme.effects", json!({ "scheme": scheme }));
        for variant in 0..4 {
            run(&mut s, "theme.variant", json!({ "variant": variant }));
            found.extend(unreadable(&s, &ids, &format!("{scheme}, variant {variant}")));
        }
    }
    all_read(&found, schemes.len() * 4 * ids.len());
}

/// The 42 tiles of the Quick Styles gallery on a Process and on a Rectangle, in each variant of a theme.
fn every_tile_reads(theme: &str) {
    let (mut s, mut ids) = with_masters(theme, "flowchart", &["process"]);
    let rectangle = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})));
    run(&mut s, "shape.set_text", json!({"id": rectangle, "text": "Word"}));
    ids.push(rectangle);
    let mut found = Vec::new();
    for row in 1..=6 {
        for column in 1..=7 {
            run(&mut s, "shape.quick_style", json!({"ids": ids, "row": row, "column": column}));
            for variant in 0..4 {
                run(&mut s, "theme.variant", json!({ "variant": variant }));
                found.extend(unreadable(&s, &ids, &format!("{theme}, variant {variant}, row {row}, column {column}")));
            }
        }
    }
    all_read(&found, 42 * 4 * ids.len());
}

/// A set of nine colours from `from` in steps of 3 of each channel, so that its dark, light and background colours are as pale, or as dark, as its accents.
fn nine_from(from: u8) -> Value {
    let names = ["accent1", "accent2", "accent3", "accent4", "accent5", "accent6", "dark", "light", "background"];
    let colours =
        names.iter().zip(0_u8..).map(|(name, k)| ((*name).to_owned(), json!(format!("#{0:02X}{0:02X}{1:02X}", from + 3 * k, from + 2 * k))));
    Value::Object(colours.collect())
}

#[test]
fn with_a_colour_set_of_nine_pale_or_nine_dark_colours_the_words_read() {
    for (name, from) in [("Pale", 0xE0), ("Dark", 0x08)] {
        let (mut s, ids) = one_of_each_style("fernwood");
        run(&mut s, "theme.colors_new", json!({"name": name, "colors": nine_from(from)}));
        let mut found = Vec::new();
        for styles in 0..4 {
            run(&mut s, "theme.variant", json!({ "styles": styles }));
            found.extend(unreadable(&s, &ids, &format!("{name}, styles {styles}")));
        }
        all_read(&found, 4 * ids.len());
    }
}

/// Fernwood's part with the font entries of its style variants as `words` gives them, one after another.
fn with_words(bytes: &[u8], words: [[u32; 4]; 4]) -> Vec<u8> {
    let xml = std::str::from_utf8(bytes).expect("the part is XML");
    let mut parts = xml.split("fontIdx=\"");
    let mut out = parts.next().expect("the head").to_owned();
    let mut entries = words.iter().flatten();
    for rest in parts {
        let (_, after) = rest.split_once('"').expect("the end of the attribute");
        out.push_str(&format!("fontIdx=\"{}\"{after}", entries.next().expect("sixteen styles")));
    }
    assert!(entries.next().is_none(), "the part names a font entry for each of sixteen styles");
    out.into_bytes()
}

/// Fernwood's part as it was written before the words of each style were picked for their fill: the styles name the entries [`OLD_WORDS`], and the fifth entry of the list of fonts is white and not
/// black. A drawing made then holds this part for good.
pub(crate) fn as_written_before(theme: &Theme) -> Arc<Theme> {
    const BLACK: &str = r#"<a:schemeClr val="dk1"><a:shade val="0"/></a:schemeClr>"#;
    let xml = String::from_utf8(with_words(&theme.bytes, OLD_WORDS)).expect("the part is XML");
    assert_eq!(xml.matches(BLACK).count(), 1, "one entry of the list of fonts is black: {xml}");
    Arc::new(diacraft_vsdx::read_theme_part(&theme.part, xml.replace(BLACK, r#"<a:schemeClr val="lt1"/>"#).as_bytes()))
}

/// A drawing made with lists whose words do not read holds its part for good. Its words read all the same, and the file is as it was.
#[test]
fn a_drawing_that_holds_a_part_with_other_lists_reads_and_keeps_its_part() {
    let (mut s, process) = process_on("fernwood");
    s.edit("other lists", |doc| {
        let theme = doc.themes.get_mut(0).expect("the theme's part");
        *theme = as_written_before(theme);
        Ok(())
    })
    .expect("the edit");
    let dir = Dir::new();
    let (made, again, moved) = (dir.path("old.vsdx"), dir.path("again.vsdx"), dir.path("moved.vsdx"));
    // A Save As writes the time of the save (`docs/commands/file.md`): both are made at one time, so that nothing else may differ.
    s.pin_clock(Some(PINNED));
    run(&mut s, "file.save_as", json!({ "path": made }));
    let mut s = Session::isolated();
    s.pin_clock(Some(PINNED));
    run(&mut s, "file.open", json!({ "path": made }));
    let part = |s: &Session| -> Theme { (**doc(s).themes.get(0).unwrap()).clone() };
    let old = part(&s);
    let entries: Vec<Option<u32>> = old.entries.style_variants.iter().flatten().flat_map(|v| v.styles.iter().map(|x| x.font_idx)).collect();
    assert_eq!(entries, OLD_WORDS.iter().flatten().map(|n| Some(*n)).collect::<Vec<_>>(), "the file holds the other lists");
    assert_eq!(look(&s, process).color, FERNWOOD_DARK);
    run(&mut s, "file.save_as", json!({ "path": again }));
    assert_eq!(dir.read("again.vsdx"), dir.read("old.vsdx"), "a save with no edit writes the same bytes");
    run(&mut s, "shape.move", json!({"ids": [process], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save_as", json!({ "path": moved }));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": moved }));
    assert_eq!(part(&s).bytes, old.bytes, "an edit leaves the part as it was");
    assert_eq!(look(&s, process).color, FERNWOOD_DARK);
    assert_eq!(color_cell(&s, process), Some(("THEMEVAL()".to_owned(), "Themed".to_owned())), "the cell keeps its call");
}

/// The formula and the saved value of the colour of the first run of a shape, its own or one it inherits.
fn color_cell(s: &Session, id: u32) -> Option<(String, String)> {
    let d = doc(s);
    let at = d.find_shape(diacraft_doc::Owner::Page(1), id)?;
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"))?;
    let FormulaSlot::Local(formula) = &found.formula.cell?.formula else { return None };
    Some((formula.source.to_string(), found.value.cell?.value.as_ref()?.text().to_owned()))
}

/// A shape of the master with a word on it, or `None` for a master that a bare page or a plain word is not for.
fn dropped_with_a_word(s: &mut Session, stencil: &str, master: &str) -> Option<u32> {
    let made = s.execute("shape.drop", &json!({"master": master, "stencil": stencil, "page": 1, "x": 4.0, "y": 4.0})).ok()?;
    let id = u32::try_from(made["id"].as_u64()?).ok()?;
    s.execute("shape.set_text", &json!({"id": id, "text": "Word"})).ok()?;
    Some(id)
}

/// The masters whose words stand beside their box: on the paper, where white words would be lost. The box of an arrow has no height, and its words stand on its body: where they do not read on the paper,
/// the picture decides.
#[test]
fn on_no_theme_are_words_beside_a_figure_white_on_the_paper() {
    let mut beside = 0;
    let mut found = Vec::new();
    for stencil in BESIDE {
        let spec = diacraft_engine::stencil::builtin_stencil(stencil).expect("the stencil");
        let masters: Vec<&str> = spec.listed().filter(|m| !m.is_hidden()).map(|m| m.id).collect();
        let (mut s, _) = with_masters("tidepool", "flowchart", &[]);
        let dropped = masters.iter().filter_map(|master| Some((*master, dropped_with_a_word(&mut s, stencil, master)?)));
        let dropped: Vec<(&str, u32)> = dropped.collect();
        // The shapes whose words are the theme's and lie beside the shape's box.
        let placed: Vec<(&str, u32)> = dropped
            .into_iter()
            .filter(|(_, id)| block_off_the_box(doc(&s), *id).is_some() && color_cell(&s, *id).is_some_and(|(call, _)| call == "THEMEVAL()"))
            .collect();
        beside += placed.len();
        let ids: Vec<u32> = placed.iter().map(|(_, id)| *id).collect();
        for theme in THEMES {
            for variant in 0..4 {
                run(&mut s, "theme.apply", json!({"theme": theme, "variant": variant}));
                for ((master, id), look) in placed.iter().zip(looks(&s, &ids)) {
                    let ratio = contrast(look.color, PAGE);
                    if ratio < READABLE && seen_contrast(doc(&s), *id, look.color).is_none_or(|seen| seen < READABLE) {
                        found.push(format!("{stencil}/{master} on {theme}, variant {variant}: {:?} on the paper, {ratio:.2}:1", look.color));
                    }
                }
            }
        }
    }
    assert!(beside >= 22, "the stencils hold masters with words beside their figure: {beside}");
    assert!(found.is_empty(), "{} places of {} draw words that cannot be read:\n{}", found.len(), beside * 20, found.join("\n"));
}

#[test]
fn the_words_follow_a_text_block_that_is_moved_off_the_shape_and_back() {
    let (mut s, process) = process_on("fernwood");
    run(&mut s, "shape.format", json!({"ids": [process], "fill": "#102040"}));
    assert_eq!(look(&s, process).color, WHITE, "on a dark blue fill");
    run(&mut s, "text.block_move", json!({"id": process, "dx": 0.0, "dy": -3.0}));
    assert_eq!(look(&s, process).color, FERNWOOD_DARK, "on the paper below it");
    run(&mut s, "text.block_move", json!({"id": process, "dx": 0.0, "dy": 3.0}));
    assert_eq!(look(&s, process).color, WHITE, "on the shape again");
}

#[test]
fn the_words_of_a_themed_shape_go_by_a_fill_of_the_persons_own() {
    let (mut s, process) = process_on("fernwood");
    let lists = look(&s, process).color;
    assert_eq!(lists, FERNWOOD_DARK);
    for (what, format, want) in [
        ("yellow", json!({"fill": "#FFE040"}), FERNWOOD_DARK),
        ("dark blue", json!({"fill": "#102040"}), WHITE),
        ("a grey neither the dark colour nor white reads on", json!({"fill": "#808080"}), Rgb(0, 0, 0)),
        ("a hatch takes the lists' colour", json!({"fill": "#102040", "fill_pattern": 5}), lists),
        ("dark blue that is seen through", json!({"fill": "#102040", "fill_pattern": 1, "fill_transparency": 100}), FERNWOOD_DARK),
        ("no fill", json!({"fill": "none"}), FERNWOOD_DARK),
    ] {
        let mut params = format;
        params["ids"] = json!([process]);
        run(&mut s, "shape.format", params);
        assert_eq!(look(&s, process).color, want, "{what}");
    }
}

/// The light colour of a colour set is no pure white. The words on a dark fill take it, as the lists of the set give it to the styles with a dark fill, and white where it does not read.
#[test]
fn on_a_colour_set_the_words_on_a_dark_fill_have_the_light_colour_of_the_set() {
    let (mut s, process) = process_on("fernwood");
    run(&mut s, "theme.color_set", json!({"set": "brine_ledger"}));
    for (fill, want) in [("#102040", Rgb(0xF4, 0xEF, 0xE3)), ("#FFE040", Rgb(0x13, 0x2A, 0x2D)), ("#757575", WHITE), ("#808080", Rgb(0, 0, 0))] {
        run(&mut s, "shape.format", json!({"ids": [process], "fill": fill}));
        assert_eq!(look(&s, process).color, want, "on {fill}");
    }
}

/// A shape whose only section has `NoFill` paints no ground, whatever its fill cells hold.
#[test]
fn the_words_of_a_shape_whose_geometry_paints_no_fill_go_by_the_paper() {
    let (mut s, process) = process_on("fernwood");
    run(&mut s, "shape.format", json!({"ids": [process], "fill": "#102040"}));
    assert_eq!(look(&s, process).color, WHITE, "a dark fill that is painted");
    run(&mut s, "sheet.set_cell", json!({"id": process, "cell": "Geometry1.NoFill", "formula": "1"}));
    assert_eq!(look(&s, process).color, FERNWOOD_DARK, "the same cells, and a section that paints no fill");
    run(&mut s, "sheet.set_cell", json!({"id": process, "cell": "Geometry1.NoFill", "formula": "0"}));
    assert_eq!(look(&s, process).color, WHITE, "and painted again");
}

#[test]
fn a_run_with_a_colour_of_its_own_keeps_it_beside_one_that_follows_the_theme() {
    let (mut s, process) = process_on("fernwood");
    run(&mut s, "text.format", json!({"ids": [process], "start": 2, "end": 4, "color": "#C04020"}));
    let runs = |s: &Session| -> Vec<String> {
        let svg = diacraft_svg::export_page(&mut diacraft_render::Renderer::new(), doc(s), 1, &diacraft_svg::SvgOptions::default()).expect("the SVG");
        colours_of_text(&String::from_utf8(svg.bytes).expect("an SVG is text"))
    };
    assert_eq!(runs(&s), ["#1e2a20", "#c04020"]);
    run(&mut s, "shape.format", json!({"ids": [process], "fill": "#102040"}));
    assert_eq!(runs(&s), ["#c04020", "#ffffff"], "the run that follows the theme turned white, and the other stayed");
}

/// The colours of the `text` and `tspan` elements of an SVG, each once, in order of their hex.
pub(super) fn colours_of_text(svg: &str) -> Vec<String> {
    let mut found: Vec<String> = svg
        .split('<')
        .filter(|element| element.starts_with("text") || element.starts_with("tspan"))
        .filter_map(|element| element.split("fill=\"").nth(1)?.split('"').next().map(str::to_ascii_lowercase))
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The four Quick Styles with the colours and the styles of two variants, where the lists' own words do not read on every fill: a picture holds the colours that `shape.formatting` answers, and an
/// `.odg` gives them back. The `.odg` says that a shape follows the theme and not what the theme gives it (`docs/commands/themes.md`), its fill as little as its words.
#[test]
fn an_svg_and_a_pdf_hold_the_colours_that_the_formatting_answers_and_an_odg_gives_them_back() {
    let (mut s, ids) = one_of_each_style("inkstone");
    run(&mut s, "theme.variant", json!({"colors": 2, "styles": 1}));
    let answered = run(&mut s, "shape.formatting", json!({ "ids": ids }));
    let shown: Vec<Rgb> = looks(&s, &ids).iter().map(|look| look.color).collect();
    let mut hex: Vec<String> = shown.iter().map(|c| format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)).collect();
    for colour in &hex {
        assert!(answered.to_string().to_ascii_lowercase().contains(colour), "{colour} in {answered}");
    }
    assert!(hex.iter().any(|c| c == "#ffffff") && hex.iter().any(|c| c != "#ffffff"), "words of two colours: {hex:?}");
    let dir = Dir::new();
    let path = dir.path("words.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    hex.sort();
    hex.dedup();
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    assert_eq!(looks(&back, &ids).iter().map(|look| look.color).collect::<Vec<_>>(), shown, "the .odg, opened again");
    for id in &ids {
        assert_eq!(color_cell(&back, *id), Some(("THEMEVAL()".to_owned(), "Themed".to_owned())), "a shape of the .odg follows the theme");
    }
    let mut renderer = diacraft_render::Renderer::new();
    let svg = diacraft_svg::export_page(&mut renderer, doc(&s), 1, &diacraft_svg::SvgOptions::default()).expect("the SVG");
    assert_eq!(colours_of_text(&String::from_utf8(svg.bytes).expect("an SVG is text")), hex, "the SVG");
    let options = diacraft_pdf::PdfOptions { compress: false, ..diacraft_pdf::PdfOptions::default() };
    let pdf = diacraft_pdf::export_page(&mut renderer, doc(&s), 1, &options).expect("the PDF");
    assert_eq!(colours_of_words(&String::from_utf8_lossy(&pdf.bytes)), hex, "the PDF");
}

/// The fill colours that were set last when a PDF's plain content shows letters, each once, in order of their hex.
fn colours_of_words(pdf: &str) -> Vec<String> {
    let mut colour = String::new();
    let mut found = Vec::new();
    for line in pdf.lines() {
        let words: Vec<&str> = line.split_ascii_whitespace().collect();
        if let [.., r, g, b, "rg"] = words[..] {
            let channel = |text: &str| text.parse::<f64>().map_or(0, |v| (v * 255.0).round() as u8);
            colour = format!("#{:02x}{:02x}{:02x}", channel(r), channel(g), channel(b));
        }
        if line.ends_with("Tj") || line.ends_with("TJ") {
            found.push(colour.clone());
        }
    }
    found.sort();
    found.dedup();
    found
}
