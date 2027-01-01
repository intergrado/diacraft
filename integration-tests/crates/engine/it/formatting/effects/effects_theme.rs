//! What the commands see of the effects a theme gives (and the theme
//! half). The drawings are made as the reference application's are: the root style holds each effect cell as a constant and
//! the `Theme` style holds it as `THEMEVAL()` beside the marker. The theme part is composed here.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Value as CalcValue};
use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::theme::theme_style_id;
use diacraft_engine::{CommandPreview, EngineError, Session};
use diacraft_testkit::theme::ThemeXml;
use diacraft_units::Unit;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::formatting::shape_cells::format::{fv, local, number, render};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

/// The effect cells the made drawing holds: what the root says of each, which the `Theme` style turns into the theme's call.
const CELLS: [(&str, &str); 12] = [
    ("GlowSize", "0"),
    ("GlowColor", "#ffffff"),
    ("GlowColorTrans", "0"),
    ("BevelTopType", "0"),
    ("BevelTopWidth", "0"),
    ("BevelLightingType", "0"),
    ("BevelLightingAngle", "0"),
    ("SketchEnabled", "0"),
    ("SketchAmount", "0"),
    ("SketchLineChange", "0"),
    ("SketchFillChange", "0"),
    ("SketchLineWeight", "0"),
];

/// A line style with no sketch.
const PLAIN_LINE: &str = "<vt:lineStyle><vt:lineEx rndg=\"0\" start=\"0\" startSize=\"2\" end=\"0\" endSize=\"2\" pattern=\"1\"/></vt:lineStyle>";

/// A glow of 63500 EMU, which is 5 points, a bevel with a lit scene turned 45 degrees: every entry of the effect list.
fn entry() -> String {
    "<a:effectStyle><a:effectLst><a:glow rad=\"63500\"><a:srgbClr val=\"336699\"/></a:glow></a:effectLst>\
<a:scene3d><a:camera prst=\"orthographicFront\"/><a:lightRig rig=\"twoPt\" dir=\"t\"><a:rot lat=\"0\" lon=\"0\" rev=\"2700000\"/></a:lightRig></a:scene3d>\
<a:sp3d><a:bevelT/></a:sp3d></a:effectStyle>"
        .to_owned()
}

/// A theme whose every effect entry is [`entry`] and whose line styles sketch from position 2 on (entry 1 reads position 2).
fn theme() -> ThemeXml {
    let sketch = "<vt:lineStyle><vt:lineEx rndg=\"0\" start=\"0\" startSize=\"2\" end=\"0\" endSize=\"2\" pattern=\"1\"/>\
<vt:sketch numPts=\"9\" lnAmp=\"10000\" fillAmp=\"20000\" lnWeight=\"3175\"/></vt:lineStyle>";
    let mut line_styles = vec![sketch.to_owned(); 7];
    line_styles[0] = PLAIN_LINE.to_owned();
    ThemeXml { effects: vec![entry(); 6], line_styles, ..ThemeXml::default() }
}

/// [`theme`] with no sketch in any line style.
fn theme_with_no_sketch() -> ThemeXml {
    ThemeXml { line_styles: vec![PLAIN_LINE.to_owned(); 7], ..theme() }
}

fn write(d: &mut Document, sheet: &SheetRef, name: &str, cell: Cell) -> Result<(), EngineError> {
    d.write_cell(sheet, &CellAddr::direct(name), CellEdit::Cell(cell), WriteOrigin::Drawing)
        .map(|_| ())
        .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
}

fn themed_cell() -> Cell {
    Cell::with_formula("THEMEVAL()", Some(CellValue::from_text("Themed")))
}

/// A drawing whose page selects the composed theme and whose root and `Theme` styles hold [`CELLS`], with a rectangle dropped on it after that.
fn made() -> (Session, u32) {
    made_with(theme())
}

/// [`made`] with another composed theme.
fn made_with(composed: ThemeXml) -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": 1}));
    let part = composed.part();
    s.edit("test: the composed theme", |d: &mut Document| {
        d.themes.push(part.clone());
        let page = SheetRef::Page(1);
        for name in ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"] {
            write(d, &page, name, Cell::constant(CellValue::from_text("40")))?;
        }
        let theme_style = SheetRef::Style(theme_style_id(d).expect("the Theme style"));
        for (name, value) in CELLS {
            write(d, &SheetRef::Style(0), name, Cell::constant(CellValue::from_text(value)))?;
            write(d, &theme_style, name, themed_cell())?;
        }
        Ok(())
    })
    .unwrap();
    let id = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    (s, id)
}

fn look(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone()
}

fn held(s: &Session, id: u32, cell: &str) -> Option<(Option<String>, String)> {
    local(doc(s), id, cell).map(|c| fv(&c))
}

fn call() -> Option<(Option<String>, String)> {
    Some((Some("THEMEVAL()".to_owned()), "Themed".to_owned()))
}

/// What calc makes of a cell of the first shape named `id` on page 1.
fn worked_out(d: &Document, id: u32, cell: &str) -> CalcValue {
    let at = CellAddress::new(SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap()), CellAddr::direct(cell));
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    Evaluator::new(d, &mut ctx).evaluate(&at)
}

fn number_of(v: &CalcValue) -> f64 {
    match v {
        CalcValue::Number(q) => q.stored,
        CalcValue::Bool(b) => f64::from(u8::from(*b)),
        other => panic!("not a number: {other:?}"),
    }
}

#[test]
fn efx_v4_no_glow_beats_the_themes_glow_and_a_quick_style_brings_it_back() {
    let (mut s, id) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}));
    let themed = look(&mut s, id)["glow"].clone();
    assert_eq!((themed["size"].clone(), themed["colour"].clone()), (json!(5.0), json!("#336699")), "the theme's glow: {themed}");

    assert_eq!(run(&mut s, "shape.glow", json!({"ids": [id], "preset": "none"}))["formatted"], 1);
    assert_eq!(number(&local(doc(&s), id, "GlowSize").unwrap()), 0.0);
    assert!(look(&mut s, id)["glow"].is_null(), "no glow");

    assert_eq!(run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}))["formatted"], 1);
    assert_eq!(held(&s, id, "GlowSize"), call(), "the glow's size is the theme's call again");
    assert_eq!(look(&mut s, id)["glow"]["size"], json!(5.0));
    // The theme sketches the shape, so the same style again is a step each time: a new seed, and the look as it was.
    let (seed, glow) = (number(&local(doc(&s), id, "SketchSeed").unwrap()), look(&mut s, id)["glow"].clone());
    assert_eq!(run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}))["formatted"], 1);
    assert_ne!(number(&local(doc(&s), id, "SketchSeed").unwrap()), seed);
    assert_eq!(look(&mut s, id)["glow"], glow);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_quick_style_puts_a_bevel_and_a_sketch_back_on_the_theme() {
    let (mut s, id) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}));
    run(&mut s, "shape.bevel", json!({"ids": [id], "top": "slant", "lighting_angle": 10}));
    s.edit("test: a sketch off", |d: &mut Document| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        write(d, &sheet, "SketchEnabled", Cell::constant(CellValue::from_text("0")))
    })
    .unwrap();
    assert_eq!(number_of(&worked_out(doc(&s), id, "SketchEnabled")), 0.0);

    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}));
    for name in ["BevelTopType", "BevelLightingAngle", "SketchEnabled"] {
        assert_eq!(held(&s, id, name), call(), "{name}");
    }
    assert_eq!(number_of(&worked_out(doc(&s), id, "SketchEnabled")), 1.0);
    let bevel = look(&mut s, id)["bevel"].clone();
    assert_eq!((bevel["top_type"].clone(), bevel["lighting_angle"].clone()), (json!(1), json!(45.0)), "{bevel}");
}

#[test]
fn a_quick_style_gives_the_sketch_cells_back_to_the_theme_and_keeps_the_seed() {
    // The five themed sketch cells that `shape.sketch` wrote follow the theme again. `SketchSeed` is not themed, and a shape the theme leaves plain keeps it.
    let (mut s, id) = made_with(theme_with_no_sketch());
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": true, "amount": 3, "line": 40, "seed": 77}));
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}));
    for name in ["SketchEnabled", "SketchAmount", "SketchLineChange", "SketchFillChange", "SketchLineWeight"] {
        assert_eq!(held(&s, id, name), call(), "{name}");
    }
    let seed = local(doc(&s), id, "SketchSeed").unwrap();
    assert_eq!((seed.formula.text(), number(&seed)), (None, 77.0));
    assert!(look(&mut s, id)["sketch"].is_null(), "the theme draws no sketch: {}", look(&mut s, id));
}

#[test]
fn a_quick_style_under_a_theme_that_sketches_gives_the_shape_a_new_seed() {
    let (mut s, id) = made();
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": true, "amount": 3, "line": 40, "seed": 77}));
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}));
    for name in ["SketchEnabled", "SketchAmount", "SketchLineChange", "SketchFillChange", "SketchLineWeight"] {
        assert_eq!(held(&s, id, name), call(), "{name}");
    }
    let seed = local(doc(&s), id, "SketchSeed").unwrap();
    assert_eq!(seed.formula.text(), None);
    assert!(is_new_seed(number(&seed), 77.0), "{}", number(&seed));
    assert_eq!(look(&mut s, id)["sketch"]["amount"], json!(9.0), "the theme's amount");
}

/// A whole number from 1 to 65,535 that is not `held`.
fn is_new_seed(seed: f64, held: f64) -> bool {
    seed.fract() == 0.0 && (1.0..=65_535.0).contains(&seed) && seed != held
}

#[test]
fn a_quick_style_gives_each_shape_the_theme_sketches_a_seed_of_its_own_in_one_step() {
    let (mut s, a) = made();
    let b = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    s.pin_sketch_seeds(Some(11));
    assert!(local(doc(&s), a, "SketchSeed").is_none(), "neither shape holds a seed");
    let before = s.history().map_or(0, |h| h.undo_len());
    assert_eq!(run(&mut s, "shape.quick_style", json!({"ids": [a, b], "row": 1, "column": 1}))["formatted"], 2);
    let (first, second) = (number(&local(doc(&s), a, "SketchSeed").unwrap()), number(&local(doc(&s), b, "SketchSeed").unwrap()));
    assert!(is_new_seed(first, 0.0) && is_new_seed(second, 0.0) && first != second, "{first} {second}");
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), before + 1, "one step");
    run(&mut s, "edit.undo", json!({}));
    assert!(local(doc(&s), a, "SketchSeed").is_none() && local(doc(&s), b, "SketchSeed").is_none(), "one undo takes both away");
}

#[test]
fn a_quick_style_gives_a_shape_that_is_not_sketched_no_seed_and_is_then_no_step_again() {
    let (mut s, id) = made_with(theme_with_no_sketch());
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}));
    assert!(local(doc(&s), id, "SketchSeed").is_none());
    assert_eq!(run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}))["formatted"], 0);
}

#[test]
fn a_quick_style_leaves_a_guarded_seed() {
    let (mut s, id) = made();
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "SketchSeed", "formula": "GUARD(5)"}));
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}));
    let seed = local(doc(&s), id, "SketchSeed").unwrap();
    assert_eq!((seed.formula.text(), number(&seed)), (Some("GUARD(5)"), 5.0));
}

#[test]
fn the_preview_of_a_quick_style_keeps_the_wobble() {
    let (mut s, id) = made();
    run(&mut s, "shape.sketch", json!({"ids": [id], "seed": 77}));
    match s.preview_command(1, "shape.quick_style", &json!({"ids": [id], "page": 1, "row": 1, "column": 1})) {
        Ok(CommandPreview::Shown(drawn)) => assert_eq!(number(&local(&drawn, id, "SketchSeed").unwrap()), 77.0),
        other => panic!("no preview: {other:?}"),
    }
}

#[test]
fn a_themed_lighting_angle_is_an_angle_and_the_shape_sheet_shows_it_as_a_rotation_angle() {
    let (mut s, id) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}));
    let answer = worked_out(doc(&s), id, "BevelLightingAngle");
    let CalcValue::Number(q) = answer else { panic!("the theme answers no number: {answer:?}") };
    assert_eq!(q.unit, Unit::AngleDefault, "{q:?}");
    assert!((q.stored - 45_f64.to_radians()).abs() < 1.0e-9, "{q:?}");
    assert_eq!(look(&mut s, id)["bevel"]["lighting_angle"], json!(45.0));
    let theme_picture = render(&s).rgba_premul;
    s.edit("test: the angle as a constant", |d: &mut Document| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        let angle = Cell::constant(CellValue::from_number(45_f64.to_radians()).unwrap()).with_unit("DEG");
        write(d, &sheet, "BevelLightingAngle", angle)
    })
    .unwrap();
    assert_eq!(render(&s).rgba_premul, theme_picture, "the theme turns the light as a 45 degree cell does");
    s.edit("test: a rotation angle to compare", |d: &mut Document| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        let turn = Cell::constant(CellValue::from_number(45_f64.to_radians()).unwrap());
        write(d, &sheet, "RotationXAngle", turn)
    })
    .unwrap();
    let cell = |s: &mut Session, name: &str| run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": name}));
    let (bevel, rotation) = (cell(&mut s, "BevelLightingAngle"), cell(&mut s, "RotationXAngle"));
    assert_eq!(bevel["value"], rotation["value"], "{bevel} and {rotation}");
    assert_eq!(bevel["unit"], rotation["unit"], "{bevel} and {rotation}");
    assert_eq!(bevel["shown"], rotation["shown"], "{bevel} and {rotation}");
    assert_eq!(bevel["shown"], "45.0000 deg", "{bevel}");
}

#[test]
fn a_themed_lighting_angle_on_a_cell_marked_deg_is_still_radians() {
    let (mut s, id) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}));
    s.edit("test: a unit on the themed cell", |d: &mut Document| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        write(d, &sheet, "BevelLightingAngle", themed_cell().with_unit("DEG"))
    })
    .unwrap();
    assert_eq!(look(&mut s, id)["bevel"]["lighting_angle"], json!(45.0));
}

#[test]
fn a_quick_style_adds_no_effect_cell_that_no_sheet_holds() {
    // DiaCraft's own root holds no effect cell, and the shape holds none of its own even though the `Theme` style it follows holds the 16: a Quick Style writes none.
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": 1}));
    let id = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 4, "column": 3}));
    for name in ["GlowSize", "SoftEdgesSize", "ReflectionSize", "BevelTopType", "BevelContourColor", "SketchEnabled", "SketchAmount"] {
        assert!(local(doc(&s), id, name).is_none(), "{name}");
    }
}

#[test]
fn hd_v9_a_diacraft_round_trip_keeps_a_theme_part_with_a_sketch() {
    let (mut s, id) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 1, "column": 1}));
    let bytes = theme().part().bytes.clone();
    assert!(doc(&s).themes.iter().any(|t| t.bytes == bytes), "the drawing holds the part");
    let dir = Dir::new();
    let path = dir.path("sketch.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    assert!(doc(&t).themes.iter().any(|t| t.bytes == bytes), "the part byte for byte");
    for (name, want) in [
        ("SketchEnabled", 1.0),
        ("SketchAmount", 9.0),
        ("SketchLineChange", 0.1),
        ("SketchFillChange", 0.2),
        ("SketchLineWeight", 3_175.0 / 914_400.0),
    ] {
        let got = number_of(&worked_out(doc(&t), id, name));
        assert!((got - want).abs() < 1.0e-9, "{name}: {got} is not {want}");
    }
}
