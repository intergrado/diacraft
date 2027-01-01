//! **A formula goes just when the shape shows another value than the one it was saved with**, whether another program changed the attribute of the shape's own style, took it off, moved it to the style above,
//! or changed the style above alone.

mod saved_once;
mod words_down_formulas;

use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Family, FormulaSlot, Shape, Sheet, Value};
use diacraft_odg::{OriginalPackage, ShownEffects, ShownGradient, ShownLooks, WriteOptions, write_with};

use crate::ext::docfile::rebuild;
use crate::support::drawing::Drawing;
use crate::write::model::plan::model_safe::rect;
use crate::write::plan::write_core::{Open, open, open_bytes, shape_mut};

const MARKERS: &str = concat!(
    r##"<draw:gradient draw:name="g" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:start-intensity="100%" draw:end-intensity="100%" draw:angle="0" draw:border="0%"/>"##,
    r#"<draw:marker draw:name="DiaCraft_20_end_20_4" svg:viewBox="0 0 20 30" svg:d="M10 0L0 30h20z"/>"#,
    r#"<draw:marker draw:name="Arrow" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/>"#,
);

const CASES: [Case; 11] = [
    Case {
        cell: "BeginArrow",
        forms: [(r#"draw:marker-start="DiaCraft_20_end_20_4" draw:marker-start-width="6.54pt""#, "4"), (r#"draw:marker-start="""#, "0")],
    },
    Case {
        cell: "EndArrow",
        forms: [(r#"draw:marker-end="DiaCraft_20_end_20_4" draw:marker-end-width="6.54pt""#, "4"), (r#"draw:marker-end="""#, "0")],
    },
    Case {
        cell: "BeginArrowSize",
        forms: [
            (r#"draw:marker-start="DiaCraft_20_end_20_4" draw:marker-start-width="6.54pt""#, "2"),
            (r#"draw:marker-start="DiaCraft_20_end_20_4" draw:marker-start-width="9.42pt""#, "4"),
        ],
    },
    Case {
        cell: "EndArrowSize",
        forms: [
            (r#"draw:marker-end="DiaCraft_20_end_20_4" draw:marker-end-width="6.54pt""#, "2"),
            (r#"draw:marker-end="DiaCraft_20_end_20_4" draw:marker-end-width="9.42pt""#, "4"),
        ],
    },
    Case { cell: "FillPattern", forms: [(r#"draw:fill="solid""#, "1"), (r#"draw:fill="none""#, "0")] },
    Case { cell: "FillPattern", forms: [(r#"draw:fill="none""#, "0"), (r#"draw:fill="solid""#, "1")] },
    Case { cell: "FillGradientEnabled", forms: [(r#"draw:fill="gradient" draw:fill-gradient-name="g""#, "1"), (r#"draw:fill="solid""#, "0")] },
    Case { cell: "FillForegnd", forms: [(r##"draw:fill-color="#112233""##, "#112233"), (r##"draw:fill-color="#445566""##, "#445566")] },
    Case { cell: "LinePattern", forms: [(r#"draw:stroke="solid""#, "1"), (r#"draw:stroke="none""#, "0")] },
    Case { cell: "LineColor", forms: [(r##"svg:stroke-color="#112233""##, "#112233"), (r##"svg:stroke-color="#445566""##, "#445566")] },
    Case { cell: "LineCap", forms: [(r#"svg:stroke-linecap="round""#, "0"), (r#"svg:stroke-linecap="square""#, "2")] },
];

/// The cells whose value another program may round, each judged by what the style and those above it say together.
const ROUNDED: [Case; 8] = [
    Case { cell: "LineWeight", forms: [(r#"svg:stroke-width="0.04in""#, "0.04"), (r#"svg:stroke-width="0.1in""#, "0.1")] },
    Case { cell: "FillForegndTrans", forms: [(r#"draw:opacity="70%""#, "0.3"), (r#"draw:opacity="15%""#, "0.85")] },
    Case { cell: "LineColorTrans", forms: [(r#"svg:stroke-opacity="70%""#, "0.3"), (r#"svg:stroke-opacity="15%""#, "0.85")] },
    Case { cell: "VerticalAlign", forms: [(r#"draw:textarea-vertical-align="bottom""#, "2"), (r#"draw:textarea-vertical-align="middle""#, "1")] },
    Case { cell: "TopMargin", forms: [(r#"fo:padding-top="0.2in""#, "0.2"), (r#"fo:padding-top="0.5in""#, "0.5")] },
    Case { cell: "BottomMargin", forms: [(r#"fo:padding-bottom="0.2in""#, "0.2"), (r#"fo:padding-bottom="0.5in""#, "0.5")] },
    Case { cell: "LeftMargin", forms: [(r#"fo:padding-left="0.2in""#, "0.2"), (r#"fo:padding-left="0.5in""#, "0.5")] },
    Case { cell: "RightMargin", forms: [(r#"fo:padding-right="0.2in""#, "0.2"), (r#"fo:padding-right="0.5in""#, "0.5")] },
];

const FORMS: [Form; 3] = [None, Some(0), Some(1)];

/// A cell that an attribute says, and two forms of that attribute with the value of each. (No attribute says `FillBkgnd`, the eleventh of the cells that are judged so.)
struct Case {
    cell: &'static str,
    forms: [(&'static str, &'static str); 2],
}

/// What a style says of the cell: nothing, or one of the two forms.
type Form = Option<usize>;

impl Case {
    fn attributes(&self, form: Form) -> &'static str {
        form.map_or("", |form| self.forms[form].0)
    }

    /// A drawing whose shape's own style and the common style above it say these forms.
    fn drawing(&self, own: Form, above: Form) -> Open {
        let above = [style("above", "", "above", self.attributes(above)), style("other", "", "other", self.attributes(Some(1)))].concat();
        let own = style("gr1", r#" style:parent-style-name="above""#, "own", self.attributes(own));
        open(&Drawing::a4().common(&format!("{MARKERS}{above}")).auto(&own).page(&rect("gr1", "2cm")))
    }

    /// The drawing saved with a formula over the value of the first form.
    fn typed(&self, own: Form, above: Form) -> Vec<u8> {
        let formula = Cell::with_formula(self.formula(), Some(Value::from_text(self.forms[0].1)));
        self.saved(self.drawing(own, above), |sheet| {
            sheet.cells.insert(CellName::new(self.cell), formula);
        })
    }

    /// The same file saved again after another edit of the shape: the first save that finds the formula in its file makes the stamp of it.
    fn with_formula(&self, own: Form, above: Form) -> Vec<u8> {
        let saved = self.noted(self.typed(own, above), "before");
        assert_eq!(self.read(&saved), self.kept(), "{} as it was saved", self.cell);
        saved
    }

    /// The file saved after an edit of another cell.
    fn noted(&self, bytes: Vec<u8>, note: &str) -> Vec<u8> {
        self.saved(open_bytes(bytes), |sheet| {
            sheet.cells.insert(CellName::new("Comment"), Cell::constant(Value::from_text(note)));
        })
    }

    /// The formula and the value as they were saved.
    fn kept(&self) -> (Option<String>, Option<String>) {
        (Some(self.formula().to_owned()), Some(self.forms[0].1.to_owned()))
    }

    /// The drawing saved after an edit of its shape.
    fn saved(&self, mut file: Open, edit: impl FnOnce(&mut Sheet)) -> Vec<u8> {
        let (id, before) = (first(&file.doc).id, looks(&file.doc));
        edit(Arc::make_mut(&mut shape_mut(&mut file.doc, 0, id).sheet));
        let options = WriteOptions { shown_effects: looks(&file.doc), shown_effects_before: before, ..WriteOptions::default() };
        let original = OriginalPackage { bytes: &file.bytes, index: &file.index };
        write_with(&file.doc, Some(&original), &options).unwrap_or_else(|e| panic!("{} {}: {e}", self.cell, self.forms[0].1)).bytes
    }

    fn formula(&self) -> &'static str {
        if self.forms[0].1.starts_with('#') { "THEMEGUARD(RGB(17,34,51))" } else { "1*1" }
    }

    /// The formula of the cell that the shape holds, and the value that it shows by its own cell or by a style above it.
    fn read(&self, bytes: &[u8]) -> (Option<String>, Option<String>) {
        let file = open_bytes(bytes.to_vec());
        let shape = first(&file.doc);
        let formula = shape.sheet.cell(self.cell).and_then(|cell| match &cell.formula {
            FormulaSlot::Local(formula) => Some(formula.source.to_string()),
            _ => None,
        });
        (formula, shown(&file.doc, shape, self.cell))
    }
}

/// A style whose mark tells it from the others.
fn style(name: &str, parent: &str, mark: &str, attributes: &str) -> String {
    let marked = mark_of(mark);
    let width = if attributes.contains("svg:stroke-width") { "" } else { r#"svg:stroke-width="0.75pt""# };
    format!(
        r#"<style:style style:name="{name}" style:family="graphic"{parent}><style:graphic-properties {width} {marked} {attributes}/></style:style>"#
    )
}

fn mark_of(style: &str) -> String {
    let width = ["own", "above", "other"].iter().position(|name| *name == style).unwrap() + 1;
    format!(r#"fo:min-width="{width}cm""#)
}

fn first(doc: &Document) -> &Shape {
    doc.pages.get(0).unwrap().shapes.get(0).unwrap()
}

/// What the caller of a save says that the shape shows: the gradient of these tests where its switch is on.
fn looks(doc: &Document) -> ShownEffects {
    let gradient = ShownGradient { dir: 0, angle: FRAC_PI_2, stops: vec![(0x00FF_0000, 0.0), (0x0000_00FF, 1.0)], see_through: None, outline: None };
    let is_on = shown(doc, first(doc), "FillGradientEnabled").as_deref() == Some("1");
    let at = (doc.pages.get(0).unwrap().id, first(doc).id);
    Arc::new(ShownLooks { gradients: is_on.then_some((at, gradient)).into_iter().collect(), ..ShownLooks::default() })
}

fn shown(doc: &Document, shape: &Shape, name: &str) -> Option<String> {
    let family = diacraft_doc::cell_info(None, name).class.family().unwrap_or(Family::Line);
    let mut sheet = &shape.sheet;
    loop {
        if let Some(value) = sheet.cell(name).and_then(|cell| cell.value.as_ref()) {
            return Some(value.text().to_lowercase());
        }
        let above = sheet.links.get(family)?;
        sheet = &doc.styles.iter().find(|style| style.id == above)?.sheet;
    }
}

/// The part with `now` in the place of the attributes that either form of the case names, in each style with the mark: a save may leave the style that it wrote anew beside the new one.
fn rewritten(part: &str, mark: &str, case: &Case, now: &str) -> String {
    let (marked, mut found) = (mark_of(mark), false);
    // A `<` begins an element, wherever it stands, and a `>` may stand in the data of a shape.
    let elements = part.split('<').map(|element| {
        if !element.contains(&marked) {
            return element.to_owned();
        }
        found = true;
        let mut element = element.to_owned();
        for attribute in case.forms.iter().flat_map(|(attributes, _)| attributes.split(' ')) {
            let name = format!(" {}=\"", attribute.split_once('=').unwrap().0);
            if let Some(from) = element.find(&name) {
                let value = from + name.len();
                element.replace_range(from..=value + element[value..].find('"').unwrap(), "");
            }
        }
        element.replacen(&marked, &format!("{marked} {now}"), 1)
    });
    let part = elements.collect::<Vec<_>>().join("<");
    assert!(found, "the style {mark} is there");
    part
}

/// The file as another program writes it, whose two styles say these forms.
fn changed(bytes: &[u8], case: &Case, own: Form, above: Form) -> Vec<u8> {
    let of_a_part = |name: &str, part: &[u8]| {
        let mark = match name {
            "content.xml" => ("own", own),
            "styles.xml" => ("above", above),
            _ => return Some(part.to_vec()),
        };
        Some(rewritten(std::str::from_utf8(part).unwrap(), mark.0, case, case.attributes(mark.1)).into_bytes())
    };
    rebuild(bytes, of_a_part, str::to_owned)
}

/// The file without DiaCraft's own attributes whose names begin so; without a beginning, as a program reads it that knows nothing of that data.
fn without(bytes: &[u8], beginning: &str) -> Vec<u8> {
    let beginning = format!(" diacraft:{beginning}");
    let strip = |part: &str| {
        let mut pieces = part.split(&beginning);
        let first = pieces.next().unwrap().to_owned();
        // Each piece begins with the rest of the name and the value: `LineColor="0123456789abcdef"`.
        pieces.fold(first, |left, piece| left + piece.splitn(3, '"').nth(2).unwrap())
    };
    rebuild(
        bytes,
        |name, part| Some(if name == "content.xml" { strip(std::str::from_utf8(part).unwrap()).into_bytes() } else { part.to_vec() }),
        str::to_owned,
    )
}

/// The shape was saved with `own` in its style, whatever stood above it, and another program leaves every pair of forms.
fn the_formula_goes_just_when_the_value_is_another(own: Form, aboves: &[Form]) {
    let mut wrong = Vec::new();
    for case in CASES.iter().chain(&ROUNDED) {
        for above in aboves {
            let saved = case.with_formula(own, *above);
            for (own_now, above_now) in FORMS.into_iter().flat_map(|own| FORMS.map(|above| (own, above))) {
                let (formula, value) = case.read(&changed(&saved, case, own_now, above_now));
                let now = own_now.or(above_now);
                let is_wrong = formula.is_some() != (now == Some(0)) || now.is_some_and(|now| value.as_deref() != Some(case.forms[now].1));
                if is_wrong {
                    let before = (own, above);
                    wrong.push(format!("{} {}: {before:?}, then {:?}: {formula:?} {value:?}", case.cell, case.forms[0].1, (own_now, above_now)));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} are wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_formula_beside_an_attribute_of_its_own_goes_just_when_the_value_is_another() {
    the_formula_goes_just_when_the_value_is_another(Some(0), &FORMS);
}

#[test]
fn a_formula_over_a_value_of_the_style_above_goes_just_when_the_value_is_another() {
    the_formula_goes_just_when_the_value_is_another(None, &[Some(0)]);
}

/// Another program moves the attribute to the style above, and DiaCraft saves an edit of another cell: the shape shows what it did. The style above then says another value.
#[test]
fn a_formula_whose_attribute_moved_to_the_style_above_goes_with_the_value_of_that_style() {
    for case in CASES.iter().chain(&ROUNDED) {
        let moved = changed(&case.with_formula(Some(0), None), case, None, Some(0));
        assert_eq!(case.read(&moved), case.kept(), "{} moved", case.cell);
        let again = case.noted(moved, "after");
        assert_eq!(case.read(&again), case.kept(), "{} saved again", case.cell);
        assert_eq!(case.read(&changed(&again, case, None, Some(1))), (None, Some(case.forms[1].1.to_owned())), "{} of the style above", case.cell);
        assert_eq!(case.read(&changed(&again, case, Some(0), Some(1))), case.kept(), "{} written again", case.cell);
    }
}

/// The same shape gets another style in DiaCraft, whose value is another: the formula stays, and the file shows its value.
#[test]
fn a_formula_whose_attribute_moved_to_the_style_above_stays_when_the_shape_gets_another_style() {
    for case in CASES.iter().chain(&ROUNDED) {
        let moved = open_bytes(changed(&case.with_formula(Some(0), None), case, None, Some(0)));
        let other = moved.doc.styles.iter().find(|style| style.name.as_deref() == Some("other")).unwrap().id;
        let under = case.saved(moved, |sheet| (sheet.links.line, sheet.links.fill, sheet.links.text) = (Some(other), Some(other), Some(other)));
        assert_eq!(case.read(&under), case.kept(), "{} {}", case.cell, case.forms[0].1);
        if case.cell == "FillGradientEnabled" {
            // The switch has no attribute without the gradient, which is that of the style that the shape left.
            continue;
        }
        assert_eq!(case.read(&without(&under, "")).1, case.kept().1, "{}: the file shows another value than the formula", case.cell);
        assert_eq!(case.read(&changed(&under, case, Some(1), Some(1))), (None, Some(case.forms[1].1.to_owned())), "{} changed afterwards", case.cell);
    }
}
