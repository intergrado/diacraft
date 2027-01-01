//! **What the first variant of a theme shows, its other variants show too** (`docs/commands/themes.md`): a fill color that is fixed is drawn under a variant with gradients, whether the shape, its
//! master or a style holds it, and nothing is written into the drawing for it. A color is fixed when nothing in it asks the theme. Any other gets the gradient, and the theme of another program paints it over
//! every color.

use diacraft_doc::{CellAddr, Document, Owner};
use diacraft_engine::Session;
use diacraft_engine::formatting::look_of;
use diacraft_engine::theme::theme_style_id;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, cell, cell_f, shape_with};
use serde_json::json;

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::formatting::shape_cells::own_fill::{SWITCH, gradients, own, rectangle, red};
use crate::support::native_common::{Dir, opened, pinned};
use crate::theme::colours::theme_words_file::as_another_program_reads;
use crate::{run, snapshot};

/// The color of a fill, whether it is a gradient, and whether the shape holds a switch.
type Fill = (Option<(u8, u8, u8)>, bool, bool);

/// Gives shape `id` the fill `formula` in its sheet, as an older DiaCraft and the readers leave it: with nothing of a gradient.
fn paint(s: &mut Session, id: u32, formula: &str) {
    run(s, "sheet.set_cell", json!({ "page": 1, "id": id, "cell": "FillForegnd", "formula": formula }));
}

/// A drawing with a rectangle so painted.
fn painted(formula: &str) -> (Session, u32) {
    let mut s = pinned();
    let id = rectangle(&mut s, 1.0);
    paint(&mut s, id, formula);
    (s, id)
}

fn is_red(d: &Document) -> bool {
    red(d) > 2_000
}

/// Whether the controls show the fill of shape `id` as a gradient.
fn is_a_gradient(d: &Document, id: u32) -> bool {
    look_of(d, 1, &[id]).expect("the look").remove(0).fx.gradient.is_some()
}

#[test]
fn a_fixed_color_of_a_shape_is_drawn_under_every_variant_of_every_theme() {
    for formula in ["RGB(255,0,0)", "THEMEGUARD(RGB(255,0,0))", "IF(Width>0,RGB(255,0,0),RGB(0,0,255))"] {
        let (mut s, id) = painted(formula);
        let mut chosen = 0;
        for theme in ["tidepool", "fernwood", "cinderglow", "inkstone", "plumline"] {
            for variant in 0..4 {
                let before = snapshot(&s);
                run(&mut s, "theme.apply", json!({ "theme": theme, "variant": variant }));
                let d = doc(&s);
                assert_eq!(own(d, id, SWITCH), None, "{formula}: {theme} {variant} writes nothing");
                assert!(is_red(d) && !is_a_gradient(d, id), "{formula}: {theme} {variant}");
                assert!(!is_red(&as_another_program_reads(d)) || variant != 1, "{formula}: {theme} {variant} has gradients");
                chosen += snapshot(&s).undo_steps - before.undo_steps;
            }
        }
        assert_eq!(chosen, 20, "one step each");
    }
}

/// A color as a file holds it, with no formula.
#[test]
fn a_color_with_no_formula_is_a_fixed_one() {
    let (mut s, id) = painted("RGB(255,0,0)");
    s.edit("plain", |d| {
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        let mut sheet = d.counted_mut(&diacraft_doc::SheetRef::Shape(at)).unwrap();
        sheet.set_cell(&CellAddr::direct("FillForegnd"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("#ff0000"))).unwrap();
        Ok(())
    })
    .unwrap();
    run(&mut s, "theme.apply", gradients());
    assert!(own(doc(&s), id, SWITCH).is_none() && is_red(doc(&s)));
}

#[test]
fn a_color_that_asks_the_theme_gets_the_gradient() {
    for formula in [
        "THEMEVAL()",
        "THEMEGUARD(THEMEVAL(\"AccentColor2\"))",
        "TINT(THEMEVAL(\"AccentColor2\"),20)",
        "LineColor",
        "THEMEVAL(\"FillColor\",RGB(255,0,0))",
        "GUARD(LineColor)",
    ] {
        let (mut s, id) = painted(formula);
        run(&mut s, "theme.apply", gradients());
        assert!(is_a_gradient(doc(&s), id) && !is_red(doc(&s)), "{formula}");
    }
    // One that a person gave stays, over the fixed color of the same shape.
    let (mut s, id) = painted("RGB(255,0,0)");
    let stops = json!([{ "position": 0, "color": "#00FF00" }, { "position": 1, "color": "#0000FF" }]);
    run(&mut s, "shape.gradient", json!({ "ids": [id], "stops": stops }));
    run(&mut s, "theme.apply", gradients());
    assert!(is_a_gradient(doc(&s), id) && !is_red(doc(&s)));
}

/// The color is the shape's until a Quick Style gives the fill back to the theme.
#[test]
fn a_quick_style_gives_the_shape_the_gradient_again() {
    let (mut s, id) = painted("RGB(255,0,0)");
    run(&mut s, "theme.apply", gradients());
    assert!(!is_a_gradient(doc(&s), id));
    let tiles = run(&mut s, "shape.quick_styles", json!({ "page": 1, "ids": [id] }));
    assert!(tiles.to_string().contains("\"stops\""), "the previews show the gradients of the theme");
    run(&mut s, "shape.quick_style", json!({ "ids": [id], "page": 1, "row": 4, "column": 2 }));
    assert!(is_a_gradient(doc(&s), id) && !is_red(doc(&s)));
}

/// Words that follow the theme stand on the color that shows.
#[test]
fn the_words_read_on_the_color() {
    let (mut s, id) = painted("RGB(255,255,224)");
    run(&mut s, "shape.set_text", json!({ "id": id, "page": 1, "text": "Word" }));
    run(&mut s, "theme.apply", gradients());
    let words = look_of(doc(&s), 1, &[id]).unwrap().remove(0).color;
    let light = u32::from(words.0) + u32::from(words.1) + u32::from(words.2);
    assert!(light < 300, "the words are dark on a pale color: {words:?}");
}

/// The color of a master, and one of a shape over its master's.
#[test]
fn the_color_of_a_master_counts_as_the_shape_s() {
    let mut s = pinned();
    let id = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    paint(&mut s, id, "RGB(255,0,0)");
    run(&mut s, "theme.apply", gradients());
    assert!(own(doc(&s), id, SWITCH).is_none() && is_red(doc(&s)));

    let dir = Dir::new();
    let outline = r#"<Section N="Geometry" IX="0"><Row T="RelMoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="RelLineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row><Row T="RelLineTo" IX="3"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row><Row T="RelLineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#;
    let frame: String = [("PinX", "1"), ("PinY", "1"), ("Width", "2"), ("Height", "1"), ("LocPinX", "1"), ("LocPinY", "0.5"), ("FillPattern", "1")]
        .iter()
        .map(|(n, v)| cell(n, v))
        .collect();
    let master = shape_with(5, r#" Type="Shape""#, &format!("{frame}{}{outline}", cell_f("FillForegnd", "#ff0000", "RGB(255,0,0)")));
    let paper = cell("PageWidth", "8") + &cell("PageHeight", "8") + &cell("PageScale", "1") + &cell("DrawingScale", "1");
    let instance = shape_with(1, r#" Type="Shape" Master="2""#, &(cell("PinX", "3") + &cell("PinY", "3")));
    let file =
        VsdxBuilder::new().master(MasterSpec::new(2, "Red").shapes(&master)).page(PageSpec::new(1, "One").sheet(&paper).shapes(&instance)).build();
    let mut s = opened(&dir.write("master.vsdx", &file));
    let before = red(doc(&s));
    assert!(before > 2_000);
    run(&mut s, "theme.apply", gradients());
    assert!(is_red(doc(&s)) && !is_a_gradient(doc(&s), 1));
    // The theme's color on the shape is over the master's fixed one.
    paint(&mut s, 1, "THEMEVAL()");
    assert!(is_a_gradient(doc(&s), 1) && !is_red(doc(&s)));
}

/// The fills of shape `id` and of all its members.
fn fills(d: &Document, id: u32) -> Vec<Fill> {
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    let look = look_of(d, 1, &[id]).unwrap().remove(0);
    let mut found = vec![(look.fill.map(|fill| (fill.0, fill.1, fill.2)), look.fx.gradient.is_some(), shape.sheet.cell(SWITCH).is_some())];
    for member in shape.children.iter() {
        found.extend(fills(d, member.id));
    }
    found
}

/// Shapes of built-in stencils whose masters have colors of their own look the same under the first two variants: a color of the master, one that the members take from their group, one of the row of a
/// group, and one that the data chooses.
#[test]
fn a_built_in_shape_with_colors_of_its_own_keeps_them() {
    for (stencil, master) in
        [("yourdon-coad", "External Entity"), ("cloud-compute", "GPU instance"), ("sticky-notes", "Yellow"), ("icon-sets", "Traffic signal 1")]
    {
        let mut s = pinned();
        let id = id_of(&run(&mut s, "shape.drop", json!({ "stencil": stencil, "master": master, "page": 1, "x": 3.0, "y": 3.0 })));
        let mut shown = |variant: u32| {
            run(&mut s, "theme.apply", json!({ "theme": "tidepool", "variant": variant }));
            fills(doc(&s), id)
        };
        let (plain, with_gradients) = (shown(0), shown(1));
        // What follows the theme has other colors there.
        let kept = plain.iter().zip(&with_gradients).filter(|(before, after)| before.0.is_some() && before.0 == after.0);
        let (fixed, gradients) = kept.fold((0, 0), |(fixed, gradients), (_, after)| (fixed + 1, gradients + usize::from(after.1)));
        assert!(fixed > 0 && gradients == 0, "{master}: {plain:?} and {with_gradients:?}");
    }
}

#[test]
fn a_member_that_takes_the_color_of_its_group_goes_by_it() {
    let (mut s, id) = painted("RGB(255,0,0)");
    let other = rectangle(&mut s, 5.0);
    let group = id_of(&run(&mut s, "shape.group", json!({ "page": 1, "ids": [id, other] })));
    paint(&mut s, other, &format!("Sheet.{group}!FillForegnd"));
    for (color, is_shaded) in [("THEMEVAL(\"AccentColor2\")", true), ("RGB(0,0,255)", false)] {
        paint(&mut s, group, color);
        run(&mut s, "theme.apply", gradients());
        assert!(!is_a_gradient(doc(&s), id) && is_red(doc(&s)));
        assert_eq!(is_a_gradient(doc(&s), other), is_shaded, "{color}");
    }
}

/// A style of a person's that stands on the style of the theme and has a color of its own.
#[test]
fn a_style_with_a_color_of_its_own_gives_it_to_its_shapes() {
    let mut s = pinned();
    let id = rectangle(&mut s, 1.0);
    run(&mut s, "theme.apply", json!({ "theme": "tidepool", "variant": 0 }));
    let theme = theme_style_id(doc(&s)).unwrap();
    let style = id_of(&run(&mut s, "style.add", json!({ "name": "Own", "based_on": theme })));
    run(&mut s, "sheet.set_cell", json!({ "style": style, "cell": "FillForegnd", "formula": "RGB(255,0,0)" }));
    run(&mut s, "style.apply", json!({ "id": style, "ids": [id], "page": 1 }));
    run(&mut s, "theme.variant", json!({ "variant": 1 }));
    assert!(doc(&s).style(style).unwrap().sheet.cell(SWITCH).is_none() && is_red(doc(&s)) && !is_a_gradient(doc(&s), id));
}

/// A shape painted in a drawing without a theme and pasted into one with gradients.
#[test]
fn a_painted_shape_that_is_pasted_under_a_theme_keeps_its_color() {
    let (mut from, id) = painted("RGB(255,0,0)");
    run(&mut from, "edit.copy", json!({ "ids": [id] }));
    let mut there = pinned();
    rectangle(&mut there, 5.0);
    run(&mut there, "theme.apply", gradients());
    let pasted = paste_from(&mut there, &fragment_of(&from));
    let id = u32::try_from(pasted["ids"][0].as_u64().unwrap()).unwrap();
    assert!(!is_a_gradient(doc(&there), id) && is_red(doc(&there)));
}

/// The files that hold what a shape looks like hold the color: an `.odg`, a drawing for the browser and a VSDX file read by a program that goes by the lists of the theme alone.
#[test]
fn the_files_of_the_drawing_hold_the_color() {
    let (mut s, id) = painted("RGB(255,0,0)");
    run(&mut s, "theme.apply", gradients());
    let dir = Dir::new();
    for name in ["a.vsdx", "a.odg", "a.diacraft"] {
        let answer = run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        assert_eq!(answer["checked"]["classes"], json!([]), "{name}: {answer}");
        let read = opened(&dir.path(name));
        assert!(is_red(doc(&read)) && !is_a_gradient(doc(&read), id), "{name}");
        assert!(!name.ends_with(".vsdx") || is_red(&as_another_program_reads(doc(&read))), "{name}: by the lists alone");
    }
    run(&mut s, "file.export", json!({ "path": dir.path("a.svg") }));
    let drawing = String::from_utf8(dir.read("a.svg")).unwrap().to_ascii_lowercase();
    assert!(drawing.contains("#ff0000") && !drawing.contains("gradient"), "{drawing}");
}
