//! The cap of a line that names none (4): flat, as another program draws it, and round for a line that DiaCraft drew. Up to 0.3.0 it named no cap for its round ends. The name of the dash tells it, and for
//! a solid line DiaCraft's data on the shape's own style. The generator of the file tells nothing: it is the program that saved last.

use diacraft_doc::Document;

use crate::support::drawing::{Drawing, meta, num, shape};

const LINE: &str = r#"<draw:line draw:style-name="gr1" svg:x1="2cm" svg:y1="2cm" svg:x2="9cm" svg:y2="4cm"/>"#;

const BOX: &str = r#"<draw:rect draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="3cm"/>"#;

const CONNECTOR: &str = r#"<draw:connector draw:style-name="gr1" svg:x1="2cm" svg:y1="2cm" svg:x2="9cm" svg:y2="6cm" svg:d="M2000 2000h3500v4000h3500" svg:viewBox="0 0 7001 4001"/>"#;

const MEASURE: &str = r#"<draw:measure draw:style-name="gr1" svg:x1="2cm" svg:y1="2cm" svg:x2="9cm" svg:y2="2cm"/>"#;

/// The dashes of the file: number 10 of DiaCraft's own for round ends and for flat ones, and one of LibreOffice's.
const DASHES: &str = concat!(
    r#"<draw:stroke-dash draw:name="DiaCraft_20_dash_20_10" draw:display-name="DiaCraft dash 10" draw:style="rect" draw:dots1="1" draw:dots1-length="0%" draw:distance="300%"/>"#,
    r#"<draw:stroke-dash draw:name="DiaCraft_20_dash_20_10_20_flat" draw:display-name="DiaCraft dash 10 flat" draw:style="rect" draw:dots1="1" draw:dots1-length="100%" draw:distance="200%"/>"#,
    r#"<draw:stroke-dash draw:name="Dot" draw:style="rect" draw:dots1="1" draw:dots1-length="100%" draw:distance="200%"/>"#
);

const ROUND_DASH: &str = r#"draw:stroke="dash" draw:stroke-dash="DiaCraft_20_dash_20_10" svg:stroke-width="0.2cm""#;

const SOLID: &str = r#"draw:stroke="solid" svg:stroke-width="0.2cm""#;

/// DiaCraft's data on a line that it drew: its geometry, and its connection points, of which it has none.
const DRAWN: &str = concat!(
    r#" diacraft:version="1" diacraft:id="1" diacraft:gone="s.Connection._" diacraft:glue="own" "#,
    r#"diacraft:s-Geometry-0="&lt;Sheet&gt;&lt;Section N=&quot;Geometry&quot; IX=&quot;0&quot;&gt;&lt;Cell N=&quot;NoFill&quot; V=&quot;1&quot;/&gt;"#,
    r#"&lt;Row T=&quot;MoveTo&quot; IX=&quot;1&quot;&gt;&lt;Cell N=&quot;X&quot; V=&quot;0&quot; F=&quot;Width*0&quot;/&gt;&lt;Cell N=&quot;Y&quot; V=&quot;0&quot;/&gt;&lt;/Row&gt;"#,
    r#"&lt;Row T=&quot;LineTo&quot; IX=&quot;2&quot;&gt;&lt;Cell N=&quot;X&quot; V=&quot;2.8661&quot; F=&quot;Width*1&quot;/&gt;&lt;Cell N=&quot;Y&quot; V=&quot;0&quot;/&gt;&lt;/Row&gt;&lt;/Section&gt;&lt;/Sheet&gt;""#
);

/// The drawing of `element`, whose own style says `own` and whose common style `above`, in a file that `generator` saved.
fn read_as(element: &str, (own, above): (&str, &str), generator: &str) -> Document {
    let common = format!(r#"{DASHES}<style:style style:name="standard" style:family="graphic"><style:graphic-properties {above}/></style:style>"#);
    let auto = format!(
        r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties {own}/></style:style>"#
    );
    let mut drawing = Drawing::a4().common(&common).auto(&auto).page(element);
    drawing.meta = Some(meta(generator));
    drawing.read().0
}

/// The `LineCap` that the reader gives `element`.
fn cap(element: &str, own: &str, above: &str) -> Option<f64> {
    let caps = ["DiaCraft/0.3.0", "DiaCraft/0.3.1", "LibreOffice/26.8.2.2$Linux_X86_64"].map(|generator| {
        let doc = read_as(element, (own, above), generator);
        shape(&doc, 0, 0).sheet.cell("LineCap").map(|cell| num(Some(cell)))
    });
    assert!(caps.iter().all(|cap| *cap == caps[0]), "the program that saved last tells nothing: {caps:?}");
    caps[0]
}

#[test]
fn a_dash_of_diacraft_says_its_ends_by_its_name() {
    let flat_dash = ROUND_DASH.replace("_20_10\"", "_20_10_20_flat\"");
    for element in [LINE, BOX, CONNECTOR] {
        assert_eq!(cap(element, ROUND_DASH, ""), None, "{element}: the round form");
        assert_eq!(cap(element, "", ROUND_DASH), None, "{element}: the round form in the style above");
        assert_eq!(cap(element, &flat_dash, ""), Some(1.0), "{element}: the flat form");
        assert_eq!(cap(element, &ROUND_DASH.replace("DiaCraft_20_dash_20_10", "Dot"), ""), Some(1.0), "{element}: LibreOffice's dash");
    }
}

#[test]
fn a_solid_line_that_diacraft_drew_is_round() {
    assert_eq!(cap(LINE, &format!("{SOLID}{DRAWN}"), ""), None);
    assert_eq!(cap(LINE, SOLID, ""), Some(1.0), "another program's line");
    assert_eq!(cap(MEASURE, SOLID, ""), Some(1.0), "its measure line");
    let formula = DRAWN.replace(r#" diacraft:gone="s.Connection._" diacraft:glue="own""#, "");
    assert_eq!(cap(LINE, &format!("{SOLID}{formula}"), ""), Some(1.0), "its line with a formula that a person gave the geometry in DiaCraft");
    let of_a_master = format!(r#"{SOLID} diacraft:version="1" diacraft:id="1" diacraft:master="4""#);
    assert_eq!(cap(LINE, &of_a_master, ""), None, "a line of a stencil");
    assert_eq!(cap(LINE, &format!("{SOLID}{DRAWN}").replace("solid", "dash"), r#"draw:stroke-dash="Dot""#), Some(1.0), "LibreOffice's dash on it");
}

/// The cap that a style names counts, whoever drew the line.
#[test]
fn a_cap_that_is_named_is_the_cap() {
    for (word, number) in [("butt", 1.0), ("round", 0.0), ("square", 2.0)] {
        for own in [format!("{SOLID}{DRAWN}"), ROUND_DASH.to_owned()] {
            assert_eq!(cap(LINE, &format!(r#"svg:stroke-linecap="{word}" {own}"#), ""), Some(number), "{word}: {own}");
            assert_eq!(cap(LINE, &own, &format!(r#"svg:stroke-linecap="{word}""#)), None, "{word} in the style above: {own}");
        }
    }
}
