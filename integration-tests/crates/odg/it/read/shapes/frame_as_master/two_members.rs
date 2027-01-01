//! The drawing, written by hand: master 1 is a group of two shapes, and the page has an instance of it, the group 9 with the members 10 and 11.

use diacraft_doc::{Document, Shape};
use diacraft_odg::ReadReport;
use diacraft_odg::test_support::stamps;

use crate::ext::docfile_cost::file_of;
use crate::support::drawing::{Drawing, shape};

const PATH: &str = "DiaCraft/document.xml";

const VIEW_BOX: &str = "0 0 21600 21600";

/// The outline of each member: the edge of its box.
pub(crate) const PATH_AS_WRITTEN: &str = "M 0 0 L 21600 0 L 21600 21600 L 0 21600 Z N";

/// The stamps of the frames of the master's shapes 6 and 7.
pub(crate) const SIX: &str = "707816b5fb20f405";
pub(crate) const SEVEN: &str = "91efb0fdd3648ba6";

/// How the data of the members says the formulas of their frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    /// By `frame-as-master`.
    Item,
    /// As the shapes' own, in `cells`.
    Long,
}

/// A member of the group.
#[derive(Clone)]
pub(crate) struct Member {
    pub(crate) id: u32,
    /// The attributes of its link.
    pub(crate) link: String,
    /// The value of `frame-as-master`.
    pub(crate) item: String,
    /// The cells that carry the same in the long form.
    pub(crate) cells: String,
    /// More of `cells`, in either form.
    pub(crate) own: String,
    /// More attributes of the style.
    pub(crate) more: String,
    /// The left and the upper edge, the width and the height, centimetres.
    pub(crate) at: [f64; 4],
    /// Where the middle of its box is in the group's frame, inches, as the save noted it.
    pub(crate) written: Option<(f64, f64)>,
    pub(crate) path: String,
    /// More attributes of the shape's element, and of its geometry.
    pub(crate) element: String,
    pub(crate) geometry: String,
}

/// The drawing.
#[derive(Clone)]
pub(crate) struct TwoMembers {
    pub(crate) members: Vec<Member>,
    pub(crate) master: String,
    pub(crate) group_name: &'static str,
}

impl TwoMembers {
    pub(crate) fn new() -> TwoMembers {
        let member = |id: u32, of: u32| Member {
            id,
            link: format!(r#"diacraft:master-shape="{of}""#),
            item: String::new(),
            cells: String::new(),
            own: String::new(),
            more: String::new(),
            at: [0.0; 4],
            written: None,
            path: PATH_AS_WRITTEN.to_owned(),
            element: String::new(),
            geometry: String::new(),
        };
        let ten = Member {
            item: format!("1 m.{SIX} c.PinX=1 c.PinY=0.5 c.LocPinX=1 c.LocPinY=0.5 c.Width=2 c.Height=1"),
            cells: long(&[
                ("PinX", "1", "Sheet.9!Width*0.5"),
                ("PinY", "0.5", "Sheet.9!Height*0.5"),
                ("Width", "2", "Sheet.9!Width*1"),
                ("Height", "1", "Sheet.9!Height*1"),
            ]),
            at: [7.62, 6.35, 5.08, 2.54],
            written: Some((1.0, 0.5)),
            ..member(10, 6)
        };
        let eleven = Member {
            item: format!("1 m.{SEVEN} c.PinX=1.7 c.PinY=0.7 c.LocPinX=0 c.LocPinY=0 c.Width=0.2 c.Height=0.2"),
            cells: long(&[
                ("PinX", "1.7", "Sheet.10!Width-0.3"),
                ("PinY", "0.7", "Sheet.9!Height-0.3"),
                ("LocPinX", "0", "Width*0"),
                ("LocPinY", "0", "Height*0"),
                ("Width", "0.2", "GUARD(0.2)"),
                ("Height", "0.2", "GUARD(0.2)"),
            ]),
            at: [11.938, 6.604, 0.508, 0.508],
            written: Some((1.8, 0.8)),
            ..member(11, 7)
        };
        TwoMembers { members: vec![ten, eleven], master: master(&seventh("Sheet.6!Width-0.3")), group_name: "Box" }
    }

    /// The drawing with a change of the member at `at`: 0 is shape 10 and 1 is shape 11.
    pub(crate) fn with(mut self, at: usize, change: impl FnOnce(&mut Member)) -> TwoMembers {
        change(self.members.get_mut(at).unwrap());
        self
    }

    pub(crate) fn drawing(&self, form: Form) -> Drawing {
        let fp = stamps::custom_outline(PATH_AS_WRITTEN, VIEW_BOX, "non-primitive");
        let (mut styles, mut shapes) = (String::new(), String::new());
        for m in &self.members {
            let id = m.id;
            let (item, carried) = match form {
                Form::Item => (format!(r#" diacraft:frame-as-master="{}""#, m.item), String::new()),
                Form::Long => (String::new(), m.cells.clone()),
            };
            let cells = if carried.is_empty() && m.own.is_empty() {
                String::new()
            } else {
                let sheet = format!("<Sheet>{carried}{}</Sheet>", m.own);
                format!(r#" diacraft:cells="{}""#, sheet.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;"))
            };
            let written = m.written.map(|(x, y)| format!(r#" diacraft:member-positions="1 {x:e} {y:e} - - - -""#)).unwrap_or_default();
            styles.push_str(&format!(
                r#"<style:style style:name="gr{id}" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:id="{id}" {}{item}{written}{cells} diacraft:fp-master="{fp}"{}/></style:style>"#,
                m.link, m.more
            ));
            let [x, y, w, h] = m.at;
            shapes.push_str(&format!(
                r#"<draw:custom-shape draw:style-name="gr{id}" svg:x="{x}cm" svg:y="{y}cm" svg:width="{w}cm" svg:height="{h}cm"{}><text:p/><draw:enhanced-geometry svg:viewBox="{VIEW_BOX}" draw:type="non-primitive" draw:enhanced-path="{}"{}/></draw:custom-shape>"#,
                m.element, m.path, m.geometry
            ));
        }
        let mut drawing = Drawing::a4().auto(&styles).page(&format!(r#"<draw:g draw:name="{}">{shapes}</draw:g>"#, self.group_name));
        let entry = r#"<diacraft:group page="page1" name="Box" id="9" master="1"/>"#;
        drawing.files.push((PATH.to_owned(), file_of(&format!("{}{entry}", self.master)).into_bytes()));
        drawing
    }

    pub(crate) fn read(&self, form: Form) -> (Document, ReadReport) {
        self.drawing(form).read()
    }
}

/// A cell of a sheet.
pub(crate) fn cell(name: &str, value: &str, formula: &str) -> String {
    format!(r#"<diacraft:Cell N="{name}" V="{value}" F="{formula}"/>"#)
}

/// The cells of the master's shape 7, with `pin_x` as the formula of its `PinX`.
pub(crate) fn seventh(pin_x: &str) -> String {
    [
        cell("PinX", "1.7", pin_x),
        cell("PinY", "0.7", "Sheet.5!Height-0.3"),
        cell("LocPinX", "0", "Width*0"),
        cell("LocPinY", "0", "Height*0"),
        cell("Width", "0.2", "GUARD(0.2)"),
        cell("Height", "0.2", "GUARD(0.2)"),
    ]
    .concat()
}

/// The master of V207, with these cells in its shape 7.
pub(crate) fn master(seventh: &str) -> String {
    let sixth = [
        cell("PinX", "1", "Sheet.5!Width*0.5"),
        cell("PinY", "0.5", "Sheet.5!Height*0.5"),
        cell("LocPinX", "1", "Width*0.5"),
        cell("LocPinY", "0.5", "Height*0.5"),
        cell("Width", "2", "Sheet.5!Width*1"),
        cell("Height", "1", "Sheet.5!Height*1"),
    ]
    .concat();
    let shape = |id: u32, cells: &str| format!(r#"<diacraft:shape id="{id}" type="Shape"><diacraft:sheet>{cells}</diacraft:sheet></diacraft:shape>"#);
    format!(
        r#"<diacraft:master id="1" name="Box"><diacraft:shape id="5" type="Group"><diacraft:sheet><diacraft:Cell N="Width" V="2"/><diacraft:Cell N="Height" V="1"/></diacraft:sheet>{}{}</diacraft:shape></diacraft:master>"#,
        shape(6, &sixth),
        shape(7, seventh)
    )
}

/// The formulas of a member's frame, as its own, each in the unit of the markup, which the item says no other of.
fn long(cells: &[(&str, &str, &str)]) -> String {
    cells.iter().map(|(name, value, formula)| format!(r#"<Cell N="{name}" V="{value}" U="CM" F="{formula}"/>"#)).collect()
}

/// The member of the group at `at`.
pub(crate) fn member(doc: &Document, at: usize) -> &Shape {
    shape(doc, 0, 0).children.get(at).unwrap()
}
