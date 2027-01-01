//! A drawing with no scale saved as a `.drawio` file and copied as a diagram, and a draw.io file with no scale opened and saved again, byte for byte: no size of such a drawing goes through a
//! scale.

use diacraft_doc::{RowKey, TextPart};
use diacraft_engine::draw::copy_diagram;
use diacraft_testkit::build::{PageBuilder, ShapeBuilder};
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};

use crate::io::formats::drawiofile::drawio_save_shapes::{lines, one_page, rect, reopen, save};

const POINT: f64 = 1.0 / 72.0;
const MM: f64 = 1.0 / 25.4;

/// The file a save of [`drawing`] writes.
const SAVED: &str = concat!(
    r#"<mxfile host="DiaCraft" agent="DiaCraft test" compressed="false">"#,
    r#"<diagram id="p1" name="Page-1" diacraftUnits="MM">"#,
    r#"<mxGraphModel page="1" pageScale="1" pageWidth="1100" pageHeight="850">"#,
    r#"<root>"#,
    r#"<mxCell id="0"/>"#,
    r#"<mxCell id="1" parent="0"/>"#,
    r#"<mxCell id="s1" value="&lt;div style=&quot;font-size:10.07px&quot;&gt;&lt;span style=&quot;font-size:13.89px&quot;&gt;run 0 &lt;/span&gt;&lt;span style=&quot;font-size:19.44px&quot;&gt;&lt;b&gt;run 1 &lt;/b&gt;&lt;/span&gt;&lt;i&gt;run 2&amp;nbsp;&lt;/i&gt;&lt;/div&gt;" style="html=1;rounded=0;points=[];fillColor=#FFFFFF;strokeColor=#000000;strokeWidth=0.69;fontFamily=Calibri;fontSize=13.89;fontColor=#000000;align=center;verticalAlign=middle;whiteSpace=wrap;spacing=0;spacingLeft=5.56;spacingRight=5.56;spacingTop=2.78;spacingBottom=2.78;labelBackgroundColor=none;" vertex="1" parent="1">"#,
    r#"<mxGeometry x="100" y="200" width="200" height="100" as="geometry"/>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="s2" value="&lt;div&gt;run 0 &lt;span style=&quot;font-size:500px&quot;&gt;&lt;u&gt;run 1&amp;nbsp;&lt;/u&gt;&lt;/span&gt;&lt;/div&gt;" style="html=1;rounded=0;points=[];fillColor=#FFFFFF;strokeColor=#000000;strokeWidth=0;fontFamily=Calibri;fontSize=1;fontColor=#000000;align=center;verticalAlign=middle;whiteSpace=wrap;spacing=0;spacingLeft=5.56;spacingRight=5.56;spacingTop=2.78;spacingBottom=2.78;labelBackgroundColor=none;" vertex="1" parent="1">"#,
    r#"<mxGeometry x="400" y="200" width="200" height="100" as="geometry"/>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="s3" style="edgeStyle=none;rounded=0;startArrow=classic;startSize=5.39;endArrow=block;endSize=10.39;strokeColor=#000000;strokeWidth=1.39;fontFamily=Calibri;align=center;verticalAlign=middle;spacing=0;spacingLeft=0;spacingRight=0;spacingTop=0;spacingBottom=0;labelBackgroundColor=none;" edge="1" parent="1">"#,
    r#"<mxGeometry relative="1" as="geometry">"#,
    r#"<mxPoint x="200" y="450" as="sourcePoint"/>"#,
    r#"<mxPoint x="500" y="450" as="targetPoint"/>"#,
    r#"</mxGeometry>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="s4" value="signal" style="edgeStyle=none;rounded=0;startArrow=open;startSize=53.13;endArrow=classic;endSize=28.13;strokeColor=#000000;strokeWidth=3.13;dashed=1;dashPattern=7 5;fontFamily=Calibri;align=center;verticalAlign=middle;spacing=0;spacingLeft=0;spacingRight=0;spacingTop=0;spacingBottom=0;labelBackgroundColor=none;" edge="1" parent="1">"#,
    r#"<mxGeometry relative="1" as="geometry">"#,
    r#"<mxPoint x="200" y="550" as="sourcePoint"/>"#,
    r#"<mxPoint x="500" y="550" as="targetPoint"/>"#,
    r#"</mxGeometry>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="s5" style="edgeStyle=none;rounded=0;startArrow=none;endArrow=oval;endSize=5;strokeColor=#000000;strokeWidth=0;fontFamily=Calibri;align=center;verticalAlign=middle;spacing=0;spacingLeft=0;spacingRight=0;spacingTop=0;spacingBottom=0;labelBackgroundColor=none;" edge="1" parent="1">"#,
    r#"<mxGeometry relative="1" as="geometry">"#,
    r#"<mxPoint x="200" y="650" as="sourcePoint"/>"#,
    r#"<mxPoint x="500" y="650" as="targetPoint"/>"#,
    r#"</mxGeometry>"#,
    r#"</mxCell>"#,
    r#"</root>"#,
    r#"</mxGraphModel>"#,
    r#"</diagram>"#,
    r#"</mxfile>"#,
);

/// The model a copy of [`drawing`] puts on the clipboard.
const COPIED: &str = concat!(
    r#"<mxGraphModel>"#,
    r#"<root>"#,
    r#"<mxCell id="0"/>"#,
    r#"<mxCell id="1" parent="0"/>"#,
    r#"<mxCell id="2" value="&lt;div style=&quot;font-size:10.07px&quot;&gt;&lt;span style=&quot;font-size:13.89px&quot;&gt;run 0 &lt;/span&gt;&lt;span style=&quot;font-size:19.44px&quot;&gt;&lt;b&gt;run 1 &lt;/b&gt;&lt;/span&gt;&lt;i&gt;run 2&amp;nbsp;&lt;/i&gt;&lt;/div&gt;" style="html=1;rounded=0;points=[];fillColor=#FFFFFF;strokeColor=#000000;strokeWidth=0.69;fontFamily=Calibri;fontSize=13.89;fontColor=#000000;align=center;verticalAlign=middle;whiteSpace=wrap;spacing=0;spacingLeft=5.56;spacingRight=5.56;spacingTop=2.78;spacingBottom=2.78;labelBackgroundColor=none;" vertex="1" parent="1">"#,
    r#"<mxGeometry x="100" y="200" width="200" height="100" as="geometry"/>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="3" value="&lt;div&gt;run 0 &lt;span style=&quot;font-size:500px&quot;&gt;&lt;u&gt;run 1&amp;nbsp;&lt;/u&gt;&lt;/span&gt;&lt;/div&gt;" style="html=1;rounded=0;points=[];fillColor=#FFFFFF;strokeColor=#000000;strokeWidth=0;fontFamily=Calibri;fontSize=1;fontColor=#000000;align=center;verticalAlign=middle;whiteSpace=wrap;spacing=0;spacingLeft=5.56;spacingRight=5.56;spacingTop=2.78;spacingBottom=2.78;labelBackgroundColor=none;" vertex="1" parent="1">"#,
    r#"<mxGeometry x="400" y="200" width="200" height="100" as="geometry"/>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="4" style="edgeStyle=none;rounded=0;startArrow=classic;startSize=5.39;endArrow=block;endSize=10.39;strokeColor=#000000;strokeWidth=1.39;fontFamily=Calibri;align=center;verticalAlign=middle;spacing=0;spacingLeft=0;spacingRight=0;spacingTop=0;spacingBottom=0;labelBackgroundColor=none;" edge="1" parent="1">"#,
    r#"<mxGeometry relative="1" as="geometry">"#,
    r#"<mxPoint x="200" y="450" as="sourcePoint"/>"#,
    r#"<mxPoint x="500" y="450" as="targetPoint"/>"#,
    r#"</mxGeometry>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="5" value="signal" style="edgeStyle=none;rounded=0;startArrow=open;startSize=53.13;endArrow=classic;endSize=28.13;strokeColor=#000000;strokeWidth=3.13;dashed=1;dashPattern=7 5;fontFamily=Calibri;align=center;verticalAlign=middle;spacing=0;spacingLeft=0;spacingRight=0;spacingTop=0;spacingBottom=0;labelBackgroundColor=none;" edge="1" parent="1">"#,
    r#"<mxGeometry relative="1" as="geometry">"#,
    r#"<mxPoint x="200" y="550" as="sourcePoint"/>"#,
    r#"<mxPoint x="500" y="550" as="targetPoint"/>"#,
    r#"</mxGeometry>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="6" style="edgeStyle=none;rounded=0;startArrow=none;endArrow=oval;endSize=5;strokeColor=#000000;strokeWidth=0;fontFamily=Calibri;align=center;verticalAlign=middle;spacing=0;spacingLeft=0;spacingRight=0;spacingTop=0;spacingBottom=0;labelBackgroundColor=none;" edge="1" parent="1">"#,
    r#"<mxGeometry relative="1" as="geometry">"#,
    r#"<mxPoint x="200" y="650" as="sourcePoint"/>"#,
    r#"<mxPoint x="500" y="650" as="targetPoint"/>"#,
    r#"</mxGeometry>"#,
    r#"</mxCell>"#,
    r#"</root>"#,
    r#"</mxGraphModel>"#,
);

/// The file a save of [`drawio_file`], opened, writes, up to its first box.
const OPENED_HEAD: &str = concat!(
    r#"<mxfile host="DiaCraft" agent="DiaCraft test" compressed="false">"#,
    r#"<diagram id="p1" name="Page-1" diacraftUnits="IN_F">"#,
    r#"<mxGraphModel page="1" pageScale="1" pageWidth="850" pageHeight="1100">"#,
    r#"<root>"#,
    r#"<mxCell id="0"/>"#,
    r#"<mxCell id="1" parent="0"/>"#,
);

/// The first box where nobody changed its label: the value the file has, in the style of a label written anew.
const BOX_AS_THE_FILE_HAS_IT: &str = r#"<mxCell id="s1" value="Room&lt;br&gt;&lt;span style=&quot;font-size:18px&quot;&gt;large&lt;/span&gt; &lt;font size=&quot;6&quot;&gt;six&lt;/font&gt; &lt;b style=&quot;font-size:2em&quot;&gt;two&lt;/b&gt;" style="html=1;rounded=0;points=[[0.5,0],[0,0.5],[0.5,1],[1,0.5]];fillColor=#FFFFFF;strokeColor=#000000;strokeWidth=2;shadow=1;fontFamily=Helvetica;fontSize=12;fontColor=#000000;align=center;verticalAlign=middle;whiteSpace=wrap;spacing=0;spacingLeft=14;spacingRight=10;spacingTop=10;spacingBottom=10;labelBackgroundColor=none;" vertex="1" parent="1">"#;

/// The first box where nothing was kept beside its label: the label is written from the model, and its sizes go through no scale.
const BOX_WRITTEN_ANEW: &str = r#"<mxCell id="s1" value="&lt;div&gt;Room&lt;br&gt;&lt;span style=&quot;font-size:18px&quot;&gt;large&lt;/span&gt; &lt;span style=&quot;font-size:32px&quot;&gt;six&lt;/span&gt; &lt;span style=&quot;font-size:24px&quot;&gt;&lt;b&gt;two&lt;/b&gt;&lt;/span&gt;&lt;/div&gt;" style="html=1;rounded=0;points=[[0.5,0],[0,0.5],[0.5,1],[1,0.5]];fillColor=#FFFFFF;strokeColor=#000000;strokeWidth=2;shadow=1;fontFamily=Helvetica;fontSize=12;fontColor=#000000;align=center;verticalAlign=middle;whiteSpace=wrap;spacing=0;spacingLeft=14;spacingRight=10;spacingTop=10;spacingBottom=10;labelBackgroundColor=none;" vertex="1" parent="1">"#;

/// The rest of that file.
const OPENED_REST: &str = concat!(
    r#"<mxGeometry x="40" y="40" width="160" height="80" as="geometry"/>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="s2" value="Lane" style="swimlane;startSize=30;rounded=0;points=[[0.5,0],[0,0.5],[0.5,1],[1,0.5]];fillColor=#FFFFFF;strokeColor=#000000;strokeWidth=2.5;fontFamily=Helvetica;fontSize=16;fontColor=#000000;fontStyle=1;align=center;verticalAlign=middle;whiteSpace=wrap;spacing=0;spacingLeft=2;spacingRight=2;spacingTop=2;spacingBottom=2;labelBackgroundColor=none;" vertex="1" parent="1">"#,
    r#"<mxGeometry x="40" y="160" width="160" height="80" as="geometry"/>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="s3" value="tiny" style="rounded=0;points=[[0.5,0],[0,0.5],[0.5,1],[1,0.5]];fillColor=#FFFFFF;strokeColor=#000000;strokeWidth=0;fontFamily=Helvetica;fontSize=1;fontColor=#000000;align=center;verticalAlign=middle;whiteSpace=wrap;spacing=0;spacingLeft=2;spacingRight=2;spacingTop=2;spacingBottom=2;labelBackgroundColor=none;" vertex="1" parent="1">"#,
    r#"<mxGeometry x="40" y="280" width="160" height="80" as="geometry"/>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="s4" value="giant" style="rounded=0;points=[[0.5,0],[0,0.5],[0.5,1],[1,0.5]];fillColor=#FFFFFF;strokeColor=#000000;strokeWidth=7.3;dashed=1;dashPattern=7 5;fontFamily=Helvetica;fontSize=500;fontColor=#000000;align=center;verticalAlign=middle;whiteSpace=wrap;spacing=0;spacingLeft=2;spacingRight=2;spacingTop=2;spacingBottom=2;labelBackgroundColor=none;" vertex="1" parent="1">"#,
    r#"<mxGeometry x="40" y="400" width="160" height="80" as="geometry"/>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="s5" value="way" style="edgeStyle=none;rounded=0;startArrow=classic;startSize=10;endArrow=block;endSize=14;strokeColor=#000000;strokeWidth=3;fontFamily=Helvetica;fontSize=13;fontColor=#000000;align=center;verticalAlign=middle;spacing=0;spacingLeft=2;spacingRight=2;spacingTop=2;spacingBottom=2;labelBackgroundColor=#FFFFFF;" edge="1" parent="1">"#,
    r#"<mxGeometry relative="1" as="geometry">"#,
    r#"<mxPoint x="300" y="500" as="sourcePoint"/>"#,
    r#"<mxPoint x="600" y="500" as="targetPoint"/>"#,
    r#"</mxGeometry>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="s6" value="beside" style="edgeLabel;fontFamily=Helvetica;fontSize=15;fontColor=#000000;align=left;verticalAlign=top;spacing=0;spacingLeft=2;spacingRight=2;spacingTop=2;spacingBottom=2;labelBackgroundColor=#FFFFFF;" vertex="1" connectable="0" parent="s5">"#,
    r#"<mxGeometry x="-0.5" y="20" relative="1" as="geometry">"#,
    r#"</mxGeometry>"#,
    r#"</mxCell>"#,
    r#"<mxCell id="s7" value="framed" style="edgeLabel;fontFamily=Helvetica;fontSize=17;fontColor=#000000;align=left;verticalAlign=top;spacing=0;spacingLeft=2;spacingRight=2;spacingTop=2;spacingBottom=2;labelBackgroundColor=#FFFFFF;labelBorderColor=#FF0000;" vertex="1" connectable="0" parent="s5">"#,
    r#"<mxGeometry x="0.5" y="20" relative="1" as="geometry">"#,
    r#"</mxGeometry>"#,
    r#"</mxCell>"#,
    r#"</root>"#,
    r#"</mxGraphModel>"#,
    r#"</diagram>"#,
    r#"</mxfile>"#,
);

/// The markup of the first box of [`drawio_file`].
const WORDS: &str = "Room&lt;br&gt;&lt;span style=&quot;font-size:18px&quot;&gt;large&lt;/span&gt; &lt;font size=&quot;6&quot;&gt;six&lt;/font&gt; &lt;b style=&quot;font-size:2em&quot;&gt;two&lt;/b&gt;";

/// `n` as a cell holds it.
fn text(n: f64) -> String {
    n.to_string()
}

/// A level line `id` from `x` to `x` + `w` at `y`, `weight` points thick, with the cells `more`.
fn way(id: u32, (x, y, w): (f64, f64, f64), weight: f64, more: &[(&str, &str)]) -> ShapeBuilder {
    let ends = [("BeginX", x), ("BeginY", y), ("EndX", x + w), ("EndY", y), ("PinX", x + w / 2.0), ("PinY", y), ("Width", w), ("Height", 0.0)];
    let line = ends.into_iter().fold(ShapeBuilder::new(id), |shape, (name, value)| shape.cell(name, &text(value)));
    let line = line.cell("LocPinX", &text(w / 2.0)).cell("LocPinY", "0").cell("Angle", "0").cell("LineColor", "#000000");
    let line = more.iter().fold(line.cell("LineWeight", &text(weight * POINT)), |shape, (name, value)| shape.cell(name, value));
    lines(line, 0, &[(0.0, 0.0), (w, 0.0)])
}

/// The words of `shape`: one run for each of `sizes` in points with the style bits beside it, in margins of 4 and 2 points.
fn words(shape: ShapeBuilder, sizes: &[(f64, u8)]) -> ShapeBuilder {
    let shape = [("LeftMargin", 4.0), ("RightMargin", 4.0), ("TopMargin", 2.0), ("BottomMargin", 2.0)]
        .into_iter()
        .fold(shape, |shape, (name, points)| shape.cell(name, &text(points * POINT)));
    let mut parts = Vec::new();
    let mut shape = shape;
    for (ix, (size, style)) in (0_u32..).zip(sizes) {
        shape = shape
            .row_cell("Character", None, RowKey::Ix(ix), "Size", &text(size * POINT))
            .row_cell("Character", None, RowKey::Ix(ix), "Style", &style.to_string())
            .row_cell("Character", None, RowKey::Ix(ix), "Color", "#000000");
        parts.extend([TextPart::Cp(ix), TextPart::Chars(format!("run {ix} ").into())]);
    }
    shape.text_parts(parts)
}

/// A page 11 by 8.5 inches at a scale of 1 mm to 1 mm: words of sizes within and past the ends of the range, lines of several weights, a dashed one and arrowheads at both ends.
fn drawing() -> PageBuilder {
    let dashed: &[(&str, &str)] = &[("LinePattern", "2"), ("BeginArrow", "1"), ("BeginArrowSize", "6"), ("EndArrow", "5"), ("EndArrowSize", "5")];
    PageBuilder::new()
        .cell("PageWidth", "11")
        .cell("PageHeight", "8.5")
        .cell_u("PageScale", &text(MM), "MM")
        .cell_u("DrawingScale", &text(MM), "MM")
        .shape(words(rect(1, 2.0, 6.0, 2.0, 1.0).cell("LineWeight", &text(0.5 * POINT)), &[(10.0, 0), (14.0, 1), (7.25, 2)]))
        .shape(words(rect(2, 5.0, 6.0, 2.0, 1.0).cell("LineWeight", "0"), &[(0.072, 0), (500.0, 4)]))
        .shape(way(
            3,
            (2.0, 4.0, 3.0),
            1.0,
            &[("LinePattern", "1"), ("EndArrow", "4"), ("EndArrowSize", "3"), ("BeginArrow", "13"), ("BeginArrowSize", "0")],
        ))
        .shape(way(4, (2.0, 3.0, 3.0), 2.25, dashed).text("signal"))
        .shape(way(5, (2.0, 2.0, 3.0), 0.0, &[("LinePattern", "1"), ("EndArrow", "10"), ("EndArrowSize", "1")]))
}

/// The cells of a draw.io file with no scale: a box of words with runs of their own, a lane, a connector with words, a label beside it and one in a border, and sizes past the ends of the range.
fn drawio_file(html: &str) -> String {
    let label = |id: &str, value: &str, style: &str, at: &str| {
        format!(
            "<mxCell id=\"{id}\" value=\"{value}\" style=\"edgeLabel;{style}\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry x=\"{at}\" y=\"20\" relative=\"1\" as=\"geometry\"/></mxCell>"
        )
    };
    let boxed = |id: &str, value: &str, style: &str, y: u32| {
        format!(
            "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"40\" y=\"{y}\" width=\"160\" height=\"80\" as=\"geometry\"/></mxCell>"
        )
    };
    let cells = [
        boxed("a", html, "rounded=0;whiteSpace=wrap;html=1;fontSize=12;strokeWidth=2;spacing=10;spacingLeft=4;shadow=1;", 40),
        boxed("s", "Lane", "swimlane;whiteSpace=wrap;startSize=30;fontSize=16;strokeWidth=2.5;", 160),
        boxed("t", "tiny", "whiteSpace=wrap;fontSize=0.5;strokeWidth=0;", 280),
        boxed("g", "giant", "whiteSpace=wrap;fontSize=900;strokeWidth=7.3;dashed=1;dashPattern=8 4;", 400),
        "<mxCell id=\"e\" value=\"way\" style=\"edgeStyle=none;rounded=0;startArrow=classic;endArrow=block;startSize=10;endSize=14;strokeWidth=3;fontSize=13;\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"300\" y=\"500\" as=\"sourcePoint\"/><mxPoint x=\"600\" y=\"500\" as=\"targetPoint\"/></mxGeometry></mxCell>"
            .to_owned(),
        label("w", "beside", "fontSize=15;", "-0.5"),
        label("b", "framed", "fontSize=17;labelBorderColor=#FF0000;labelBackgroundColor=#FFFFFF;", "0.5"),
    ]
    .concat();
    let page = format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageWidth=\"850\" pageHeight=\"1100\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    );
    mxfile(&[page])
}

#[test]
fn a_drawing_with_no_scale_is_saved_and_copied_byte_for_byte() {
    diacraft_engine::measure::use_bundled_fonts();
    assert_eq!(save(&one_page(drawing())).0, SAVED);
    assert_eq!(copy_diagram(&one_page(drawing()), 1, &[1, 2, 3, 4, 5]).expect("a copy").xml, COPIED);
}

#[test]
fn a_draw_io_file_with_no_scale_is_opened_and_saved_byte_for_byte() {
    diacraft_engine::measure::use_bundled_fonts();
    assert_eq!(save(&reopen(&drawio_file(WORDS))).0, [OPENED_HEAD, BOX_AS_THE_FILE_HAS_IT, OPENED_REST].concat());
}

#[test]
fn a_label_written_anew_in_a_draw_io_file_with_no_scale_goes_through_no_scale() {
    diacraft_engine::measure::use_bundled_fonts();
    // A label with a comment in its markup is never kept, and the comment changes nothing in the drawing.
    let words = format!("{WORDS}&lt;!----&gt;");
    assert_eq!(save(&reopen(&drawio_file(&words))).0, [OPENED_HEAD, BOX_WRITTEN_ANEW, OPENED_REST].concat());
}
