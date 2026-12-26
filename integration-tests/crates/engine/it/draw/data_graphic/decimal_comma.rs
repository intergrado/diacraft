//! A field of Shape Data that holds a number and whose formula joins it to a text, in a drawing whose language writes a decimal comma: the field and a data bar read the number, as they do
//! where the language writes the point.

use std::sync::Arc;

use diacraft_doc::{RowKey, SectionKey, Shape};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use crate::sheetview::sheet_cross_pages::session_of;
use crate::{check_session, run};

/// The share of its range that the data bar of shape 1 draws.
fn share_drawn(s: &Session) -> Option<f64> {
    let share = |part: &Shape| {
        let row = part.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name("DataFraction"))?;
        row.cells.get("Value")?.value.as_ref()?.number()
    };
    let page = s.document().unwrap().pages.get(0).unwrap();
    page.shapes.walk().find_map(|(part, _)| share(part))
}

#[test]
fn a_number_field_whose_formula_joins_a_fraction_to_a_text_holds_the_number() {
    for (language, words) in [("en-US", "40.5"), ("de-DE", "40,5")] {
        let shape = ShapeBuilder::new(1).cell("PinX", "2").cell("PinY", "2").cell("Width", "1").cell("Height", "1");
        let mut built = DocBuilder::new().page(1, PageBuilder::new().name("Page-1").shape(shape)).build();
        Arc::make_mut(&mut built.props).language = Some(language.into());
        let mut s = session_of(built);
        let fields = json!([
            {"label": "Plain", "name": "Plain", "type": "number"},
            {"label": "Pictured", "name": "Pictured", "type": "number", "format": "0.00"},
            {"label": "Words", "name": "Words", "type": "string"}
        ]);
        run(&mut s, "shapedata.define", json!({"id": 1, "fields": fields}));
        for name in ["Plain", "Pictured", "Words"] {
            run(&mut s, "sheet.set_cell", json!({"id": 1, "cell": format!("Prop.{name}.Value"), "formula": r#"=""&40.5"#}));
        }
        let fields = run(&mut s, "shapedata.list", json!({"id": 1}))["fields"].as_array().unwrap().clone();
        let of = |name: &str| fields.iter().find(|f| f["row"] == name).map(|f| (f["value"].clone(), f["shown"].clone())).unwrap();
        assert_eq!(of("Words"), (json!(words), json!(words)), "{language}: a text field shows the text");
        assert_eq!(of("Plain"), (json!("40.5"), json!("40.5")), "{language}");
        assert_eq!(of("Pictured").0, json!("40.5"), "{language}");
        run(&mut s, "data_graphic.define", json!({"name": "Bars", "items": [{"type": "data_bar", "field": "{Plain}", "style": "Progress bar"}]}));
        run(&mut s, "data_graphic.apply", json!({"graphic": "Bars", "ids": [1]}));
        let share = share_drawn(&s).unwrap_or_else(|| panic!("{language}: no data bar"));
        assert!((share - 0.405).abs() < 1.0e-9, "{language}: the bar draws {share}");
        assert_eq!(check_session(&s), Ok(()), "{language}");
    }
}
