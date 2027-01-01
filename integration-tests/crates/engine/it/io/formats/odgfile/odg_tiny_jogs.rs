//! **A connector whose two ends are a few thousandths of a millimetre apart is drawn alike in the session and in the file opened again**. Its route goes
//! aside there by a length that no path of an `.odg` can say, and the shaft under an arrowhead is cut as if it did not.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_page_drawn::drawn_again;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, open_drawing};

/// An arrowhead longer than the leg it stands on.
const TIP: &str = r#"<draw:marker draw:name="Tip" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/>"#;

/// The styles of the connectors: an arrowhead at the end, one at the begin, and one on a line that shows what is under it.
const STYLES: &str = concat!(
    r#"<style:style style:name="end" style:family="graphic"><style:graphic-properties draw:marker-end="Tip" draw:marker-end-width="0.3cm"/></style:style>"#,
    r#"<style:style style:name="begin" style:family="graphic"><style:graphic-properties draw:marker-start="Tip" draw:marker-start-width="0.3cm"/></style:style>"#,
    r#"<style:style style:name="clear" style:family="graphic"><style:graphic-properties svg:stroke-opacity="50%" draw:marker-end="Tip" draw:marker-end-width="0.3cm"/></style:style>"#,
);

/// The middle of the shape's top is at 5.6965 cm, and the free end of the connector at 5.696 cm.
fn drawing(style: &str, more: &str) -> Drawing {
    let shape = r#"<draw:custom-shape draw:style-name="gr1" xml:id="b" draw:id="b" svg:x="2cm" svg:y="3.8cm" svg:width="7.393cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#;
    let ends = if style == "begin" {
        r#"svg:x1="5.697cm" svg:y1="3.8cm" svg:x2="5.696cm" svg:y2="3.2cm" draw:start-shape="b" draw:start-glue-point="0""#
    } else {
        r#"svg:x1="5.696cm" svg:y1="3.2cm" svg:x2="5.697cm" svg:y2="3.8cm" draw:end-shape="b" draw:end-glue-point="0""#
    };
    let new = Drawing::new();
    let auto = format!("{}{STYLES}", new.auto);
    Drawing { auto, ..new }.common(TIP).page(&format!(r#"{shape}<draw:connector draw:style-name="{style}" {ends} {more}/>"#))
}

fn edits() -> [(&'static str, Value); 2] {
    [("shape.change", json!({ "stencil": "basic", "master": "ellipse" })), ("shape.size", json!({ "width": 2.0003 }))]
}

#[test]
fn odg_a_connector_with_a_tiny_jog_under_its_arrowhead_is_drawn_alike_when_the_file_is_opened_again() {
    for style in ["end", "begin", "clear"] {
        for more in ["", r#"svg:d="M5696 3200v300h1v300""#] {
            // The path is that of the connector that ends at the shape.
            if style == "begin" && !more.is_empty() {
                continue;
            }
            for (command, mut params) in edits() {
                let dir = Dir::new();
                let mut s: Session = open_drawing(&dir, &drawing(style, more));
                let shape = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
                params["ids"] = json!([shape]);
                run(&mut s, command, params);
                drawn_again(&mut s, &dir, &format!("style {style}, `{more}`, {command}"));
            }
        }
    }
}

/// A group of a connector with no place, a frame, and a connector 1.77 cm long with an arrowhead, which begins at the height `level` and ends `jog` hundredths of a millimetre lower, in the middle of
/// its way.
fn grouped(level: f64, jog: u32) -> Drawing {
    let new = Drawing::new();
    let auto = format!(
        r#"{}<style:style style:name="tip" style:family="graphic"><style:graphic-properties draw:marker-end="Tip"/></style:style>"#,
        new.auto
    );
    let end = level + f64::from(jog) / 1000.0;
    Drawing { auto, ..new }.common(TIP).page(&format!(
        r#"<draw:g><draw:connector/><draw:frame svg:width="3.657cm" svg:x="18.453cm"/><draw:connector draw:style-name="tip" svg:x1="16.73cm" svg:y1="{level:.3}cm" svg:x2="18.5cm" svg:y2="{end:.3}cm"/></draw:g>"#
    ))
}

#[test]
fn odg_a_connector_with_a_jog_of_a_few_hundredths_is_drawn_alike_when_the_file_is_opened_again() {
    for jog in [4, 5, 6] {
        for level in [1.82, 17.061] {
            // The jog comes under the arrowhead when the group is made as narrow as this.
            for width in [2.0, 2.4, 2.51] {
                let dir = Dir::new();
                let mut s = open_drawing(&dir, &grouped(level, jog));
                let group = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
                run(&mut s, "shape.size", json!({ "ids": [group], "width": width }));
                drawn_again(&mut s, &dir, &format!("a jog of {jog} hundredths at {level} cm, {width} inch wide"));
            }
        }
    }
}
