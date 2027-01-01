//! The ordinary edits of a look, a copy, another shape in the place of the box, and a new name.

use serde_json::{Value as Json, json};

pub(super) const EDITS: [Edit; 23] = [
    edit("a quick style", "shape.quick_style", On::Both, r#"{"row": 3, "column": 2}"#),
    edit("a strong quick style", "shape.quick_style", On::Both, r#"{"row": 6, "column": 4}"#),
    edit("a theme", "theme.apply", On::TheDrawing, r#"{"theme": "tidepool"}"#),
    edit("no theme", "theme.apply", On::TheDrawing, r#"{"theme": "none"}"#),
    edit("another theme", "theme.apply", On::TheDrawing, r#"{"theme": "fernwood", "variant": 2}"#),
    edit("a fill of a color", "shape.format", On::TheBox, r##"{"fill": "#00aa00"}"##),
    edit("no fill", "shape.format", On::TheBox, r#"{"fill": "none"}"#),
    edit("a fill of the theme", "shape.format", On::TheBox, r#"{"fill": "theme:accent2"}"#),
    edit("the default fill", "shape.format", On::TheBox, r#"{"fill": "default"}"#),
    edit("a gradient", "shape.gradient", On::TheBox, r#"{"on": true}"#),
    edit("no gradient", "shape.gradient", On::TheBox, r#"{"on": false}"#),
    edit("a line end", "shape.format", On::TheLine, r#"{"end_arrow": 13}"#),
    edit("no line end", "shape.format", On::TheLine, r#"{"end_arrow": 0}"#),
    edit("a large line end", "shape.format", On::TheLine, r#"{"end_arrow_size": 4}"#),
    edit("a medium line end", "shape.format", On::TheLine, r#"{"end_arrow_size": 2}"#),
    edit("a wide line", "shape.format", On::TheLine, r#"{"weight": 3}"#),
    edit("the default line", "shape.format", On::TheLine, r#"{"line": "default"}"#),
    edit("a connector style", "theme.connectors", On::TheDrawing, r#"{"scheme": "switchback"}"#),
    edit("a dashed line", "shape.format", On::Both, r#"{"pattern": 10}"#),
    edit("a copy", "shape.duplicate", On::Both, "{}"),
    edit("another shape", "shape.change", On::TheBox, r#"{"stencil": "basic", "master": "ellipse"}"#),
    edit("a name", "shape.rename", On::TheBoxAlone, r#"{"name": "Pump"}"#),
    edit("another name", "shape.rename", On::TheBoxAlone, r#"{"name": "Valve & <pipe>"}"#),
];

/// The shapes that an edit is made on.
#[derive(Clone, Copy)]
enum On {
    TheBox,
    /// The box, for a command that takes one shape.
    TheBoxAlone,
    TheLine,
    Both,
    /// The drawing, which has one theme.
    TheDrawing,
}

/// An edit that a person makes: a command, the shapes it is made on, and its parameters as the text of a JSON object.
pub(super) struct Edit {
    pub(super) name: &'static str,
    command: &'static str,
    on: On,
    params: &'static str,
}

impl Edit {
    /// The command and its parameters for the box and the line of these numbers.
    pub(super) fn on(&self, [the_box, the_line]: [u32; 2]) -> (&'static str, Json) {
        let mut params: Json = serde_json::from_str(self.params).unwrap();
        match self.on {
            On::TheBox => params["ids"] = json!([the_box]),
            On::TheBoxAlone => params["id"] = json!(the_box),
            On::TheLine => params["ids"] = json!([the_line]),
            On::Both => params["ids"] = json!([the_box, the_line]),
            On::TheDrawing => {}
        }
        (self.command, params)
    }
}

const fn edit(name: &'static str, command: &'static str, on: On, params: &'static str) -> Edit {
    Edit { name, command, on, params }
}
