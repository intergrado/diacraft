//! The styles and the tables of the vectors, and what a test asks of a grid.

use diacraft_doc::TextPart;
use diacraft_odg::ReadReport;
use diacraft_odg::table::{Axis, Grid, GridCell, Pen};

use crate::support::drawing::Drawing;

/// `office:styles` of the vectors.
pub const COMMON: &str = r##"  <style:default-style style:family="graphic">
    <style:graphic-properties/>
    <style:paragraph-properties/>
    <style:text-properties style:font-name="Liberation Sans" fo:font-family="'Liberation Sans'" fo:font-size="10pt"/>
  </style:default-style>
  <style:style style:name="base" style:family="table-cell">
    <style:graphic-properties draw:fill="solid" draw:fill-color="#dddddd" fo:padding-top="0.1cm" fo:padding-bottom="0.1cm" fo:padding-left="0.1cm" fo:padding-right="0.1cm"/>
    <style:paragraph-properties fo:border="0.57pt solid #ffffff"/>
    <style:text-properties style:font-name="Liberation Sans" fo:font-size="10pt"/>
  </style:style>
  <style:style style:name="head" style:family="table-cell" style:parent-style-name="base"><style:graphic-properties draw:fill="solid" draw:fill-color="#a00000"/></style:style>
  <style:style style:name="foot" style:family="table-cell" style:parent-style-name="base"><style:graphic-properties draw:fill="solid" draw:fill-color="#b00000"/></style:style>
  <style:style style:name="lead" style:family="table-cell" style:parent-style-name="base"><style:graphic-properties draw:fill="solid" draw:fill-color="#00a000"/></style:style>
  <style:style style:name="tail" style:family="table-cell" style:parent-style-name="base"><style:graphic-properties draw:fill="solid" draw:fill-color="#00b000"/></style:style>
  <style:style style:name="rowa" style:family="table-cell" style:parent-style-name="base"><style:graphic-properties draw:fill="solid" draw:fill-color="#8080ff"/></style:style>
  <style:style style:name="rowb" style:family="table-cell" style:parent-style-name="base"><style:graphic-properties draw:fill="solid" draw:fill-color="#c0c0ff"/></style:style>
  <style:style style:name="cola" style:family="table-cell" style:parent-style-name="base"><style:graphic-properties draw:fill="solid" draw:fill-color="#ffff80"/></style:style>
  <style:style style:name="colb" style:family="table-cell" style:parent-style-name="base"><style:graphic-properties draw:fill="solid" draw:fill-color="#ffffc0"/></style:style>
  <table:table-template table:name="plain"><table:body table:style-name="base"/></table:table-template>
  <table:table-template table:name="full">
    <table:first-row table:style-name="head"/>
    <table:last-row table:style-name="foot"/>
    <table:first-column table:style-name="lead"/>
    <table:last-column table:style-name="tail"/>
    <table:even-rows table:style-name="rowa"/>
    <table:odd-rows table:style-name="rowb"/>
    <table:even-columns table:style-name="cola"/>
    <table:odd-columns table:style-name="colb"/>
    <table:body table:style-name="base"/>
  </table:table-template>"##;

/// `office:automatic-styles` of the vectors.
pub const AUTO: &str = r##"  <style:style style:name="c2" style:family="table-column"><style:table-column-properties style:column-width="2cm"/></style:style>
  <style:style style:name="c3" style:family="table-column"><style:table-column-properties style:column-width="3cm"/></style:style>
  <style:style style:name="c4" style:family="table-column"><style:table-column-properties style:column-width="4cm"/></style:style>
  <style:style style:name="r1" style:family="table-row"><style:table-row-properties style:row-height="1cm"/></style:style>
  <style:style style:name="r2" style:family="table-row"><style:table-row-properties style:row-height="2cm"/></style:style>
  <style:style style:name="low" style:family="table-row"><style:table-row-properties style:row-height="0.2cm"/></style:style>
  <style:style style:name="red" style:family="table-cell"><style:graphic-properties draw:fill="solid" draw:fill-color="#ff0000"/></style:style>
  <style:style style:name="green" style:family="table-cell"><style:graphic-properties draw:fill="solid" draw:fill-color="#00ff00"/></style:style>
  <style:style style:name="blue" style:family="table-cell"><style:graphic-properties draw:fill="solid" draw:fill-color="#0000ff"/></style:style>
  <style:style style:name="edge" style:family="table-cell"><style:paragraph-properties fo:border="1pt solid #ff0000"/></style:style>
  <style:style style:name="wide" style:family="table-cell"><style:paragraph-properties fo:border="2pt solid #0000ff"/></style:style>
  <style:style style:name="twin" style:family="table-cell"><style:paragraph-properties fo:border="none" fo:border-bottom="3pt double #00aa00"/></style:style>
  <style:style style:name="dash" style:family="table-cell"><style:paragraph-properties fo:border="none" fo:border-bottom="1pt dashed #aa00aa"/></style:style>
  <style:style style:name="mid" style:family="table-cell">
    <style:graphic-properties draw:textarea-vertical-align="middle"/>
    <style:paragraph-properties fo:text-align="center"/>
  </style:style>
  <style:style style:name="low1" style:family="table-cell">
    <style:graphic-properties draw:textarea-vertical-align="bottom" fo:padding-bottom="0.3cm" fo:padding-right="0.5cm"/>
    <style:paragraph-properties fo:text-align="end"/>
  </style:style>
  <style:style style:name="inset" style:family="table-cell"><style:graphic-properties fo:padding-left="0.4cm" fo:padding-top="0.6cm"/></style:style>
  <style:style style:name="big" style:family="table-cell"><style:text-properties fo:font-size="16pt" fo:color="#0000ff"/></style:style>
  <style:style style:name="other" style:family="table-cell">
    <style:table-cell-properties fo:background-color="#ffcc99" fo:border="4.5pt solid #99ccff" fo:padding="0.3cm" style:vertical-align="middle"/>
    <style:text-properties style:font-name="Liberation Sans" fo:font-size="10pt"/>
  </style:style>
  <style:style style:name="red1" style:family="table-cell"><style:paragraph-properties fo:border="1pt solid #ff0000"/></style:style>
  <style:style style:name="blue1" style:family="table-cell"><style:paragraph-properties fo:border="1pt solid #0000ff"/></style:style>
  <style:style style:name="pale" style:family="table-cell"><style:graphic-properties draw:fill="solid" draw:fill-color="#ff0000" draw:opacity="40%"/></style:style>
  <style:style style:name="back" style:family="table-cell"><style:table-cell-properties fo:background-color="#ffcc99"/></style:style>
  <style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:margin-top="0.2cm" fo:margin-bottom="0.3cm"/></style:style>
  <style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold" fo:color="#ff0000"/></style:style>"##;

pub const V1: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c3"/>
  <table:table-column table:style-name="c4"/>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>Ab</text:p></table:table-cell>
    <table:table-cell><text:p>Cd</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r2">
    <table:table-cell><text:p>Ef</text:p></table:table-cell>
    <table:table-cell/>
  </table:table-row>
</table:table>
"##;

pub const V2: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c3"/>
  <table:table-column table:style-name="c4"/>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>Ab</text:p></table:table-cell>
    <table:table-cell><text:p>Cd</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r2">
    <table:table-cell><text:p>Ef</text:p></table:table-cell>
    <table:table-cell><text:p>Gh</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V3: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c4"/>
  <table:table-row table:style-name="low">
    <table:table-cell><text:p>a<text:line-break/>b<text:line-break/>c</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>d</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V4: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c4"/>
  <table:table-row table:style-name="r2">
    <table:table-cell><text:p>a<text:line-break/>b</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>c</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r2">
    <table:table-cell><text:p>d</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V5: &str = r##"<table:table table:template-name="full" table:use-first-row-styles="true" table:use-last-row-styles="true" table:use-first-column-styles="true" table:use-last-column-styles="true" table:use-banding-rows-styles="true" table:use-banding-columns-styles="true">
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c2"/>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell><text:p>x</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell><text:p>x</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell><text:p>x</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell><text:p>x</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V6: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c2" table:default-cell-style-name="green"/>
  <table:table-column table:style-name="c2" table:default-cell-style-name="green"/>
  <table:table-column table:style-name="c2" table:default-cell-style-name="green"/>
  <table:table-row table:style-name="r1">
    <table:table-cell table:style-name="red"><text:p>a</text:p></table:table-cell>
    <table:table-cell><text:p>b</text:p></table:table-cell>
    <table:table-cell><text:p>c</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1" table:default-cell-style-name="blue">
    <table:table-cell table:style-name="red"><text:p>d</text:p></table:table-cell>
    <table:table-cell><text:p>e</text:p></table:table-cell>
    <table:table-cell><text:p>f</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V7: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c2"/>
  <table:table-row table:style-name="r1">
    <table:table-cell table:style-name="edge"><text:p>a</text:p></table:table-cell>
    <table:table-cell><text:p>b</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>c</text:p></table:table-cell>
    <table:table-cell><text:p>d</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V8: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c2"/>
  <table:table-row table:style-name="r1">
    <table:table-cell table:style-name="edge"><text:p>a</text:p></table:table-cell>
    <table:table-cell table:style-name="wide"><text:p>b</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell table:style-name="twin"><text:p>c</text:p></table:table-cell>
    <table:table-cell table:style-name="edge"><text:p>d</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell table:style-name="dash"><text:p>e</text:p></table:table-cell>
    <table:table-cell table:style-name="edge"><text:p>f</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V9: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c3"/>
  <table:table-column table:style-name="c4"/>
  <table:table-row table:style-name="r1">
    <table:table-cell table:style-name="red" table:number-columns-spanned="2"><text:p>a</text:p></table:table-cell>
    <table:covered-table-cell/>
    <table:table-cell table:style-name="blue" table:number-rows-spanned="3"><text:p>b</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>c</text:p></table:table-cell>
    <table:table-cell><text:p>d</text:p></table:table-cell>
    <table:covered-table-cell/>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>e</text:p></table:table-cell>
    <table:table-cell><text:p>f</text:p></table:table-cell>
    <table:covered-table-cell/>
  </table:table-row>
</table:table>
"##;

pub const V10: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c4"/>
  <table:table-row table:style-name="r1">
    <table:table-cell table:style-name="red" table:number-rows-spanned="2"><text:p>a</text:p></table:table-cell>
    <table:table-cell table:style-name="blue" table:number-rows-spanned="2"><text:p>b</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:covered-table-cell/>
    <table:covered-table-cell/>
  </table:table-row>
  <table:table-row table:style-name="r2">
    <table:table-cell><text:p>c</text:p></table:table-cell>
    <table:table-cell><text:p>d</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V11: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c3"/>
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c4"/>
  <table:table-row table:style-name="r2">
    <table:table-cell table:style-name="mid"><text:p>Hx</text:p></table:table-cell>
    <table:table-cell table:style-name="low1"><text:p>Hx</text:p></table:table-cell>
    <table:table-cell table:style-name="inset"><text:p>Hx</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V12: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c4"/>
  <table:table-column table:style-name="c4"/>
  <table:table-row table:style-name="r2">
    <table:table-cell table:style-name="red"><text:p text:style-name="P1">one</text:p><text:p text:style-name="P1">two</text:p></table:table-cell>
    <table:table-cell table:style-name="big"><text:p>one <text:span text:style-name="T1">two</text:span></text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V13: &str = r##"<table:table>
  <table:table-column table:style-name="c3"/>
  <table:table-column table:style-name="c3"/>
  <table:table-row table:style-name="r2">
    <table:table-cell table:style-name="other"><text:p>Hx</text:p></table:table-cell>
    <table:table-cell table:style-name="other"><text:p>Hx</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V14: &str = r##"<table:table>
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c2"/>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>Hx</text:p></table:table-cell>
    <table:table-cell/>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell/>
    <table:table-cell/>
  </table:table-row>
</table:table>
"##;

pub const V15: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c2"/>
  <table:table-row table:style-name="r1">
    <table:table-cell table:style-name="red" table:number-columns-spanned="5"><text:p>a</text:p></table:table-cell>
    <table:covered-table-cell/>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell table:style-name="blue" table:number-rows-spanned="9"><text:p>b</text:p></table:table-cell>
    <table:table-cell><text:p>c</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:covered-table-cell/>
    <table:table-cell><text:p>d</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V16: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c4"/>
  <table:table-row table:style-name="r1">
    <table:table-cell><text:p>one two three four five six seven</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V17: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c2"/>
  <table:table-row table:style-name="r1">
    <table:table-cell table:style-name="red1"><text:p>a</text:p></table:table-cell>
    <table:table-cell table:style-name="blue1"><text:p>b</text:p></table:table-cell>
    <table:table-cell table:style-name="red1"><text:p>c</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell table:style-name="blue1"><text:p>d</text:p></table:table-cell>
    <table:table-cell table:style-name="red1"><text:p>e</text:p></table:table-cell>
    <table:table-cell table:style-name="blue1"><text:p>f</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V18: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c2"/>
  <table:table-row table:style-name="r1">
    <table:table-cell table:style-name="pale"><text:p>a</text:p></table:table-cell>
    <table:table-cell table:style-name="back"><text:p>b</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V19: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c4"/>
  <table:table-row table:style-name="low">
    <table:table-cell table:number-rows-spanned="2"><text:p>a<text:line-break/>b<text:line-break/>c<text:line-break/>d</text:p></table:table-cell>
    <table:table-cell><text:p>e</text:p></table:table-cell>
  </table:table-row>
  <table:table-row table:style-name="low">
    <table:covered-table-cell/>
    <table:table-cell><text:p>f</text:p></table:table-cell>
  </table:table-row>
</table:table>
"##;

pub const V20: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c2" table:number-columns-repeated="2"/>
  <table:table-column table:style-name="c2"/>
  <table:table-header-rows>
    <table:table-row table:style-name="r1">
      <table:table-cell table:number-columns-repeated="2"><text:p>x</text:p></table:table-cell>
      <table:table-cell><text:p>y</text:p></table:table-cell>
    </table:table-row>
  </table:table-header-rows>
  <table:table-row table:style-name="r1" table:number-rows-repeated="2">
    <table:table-cell><text:p>p</text:p></table:table-cell>
    <table:table-cell table:number-columns-repeated="2"/>
  </table:table-row>
</table:table>
"##;

pub const V21: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="s1"/>
  <table:table-column table:style-name="s3"/>
  <table:table-row table:style-name="r0">
    <table:table-cell><text:p>x</text:p></table:table-cell>
    <table:table-cell/>
    <table:table-cell/>
  </table:table-row>
  <table:table-row table:style-name="r1">
    <table:table-cell/>
    <table:table-cell/>
    <table:table-cell/>
  </table:table-row>
</table:table>
"##;

pub const V22: &str = r##"<table:table table:template-name="plain">
  <table:table-column table:style-name="c2"/>
  <table:table-column table:style-name="c4"/>
  <table:table-row table:style-name="r1">
    <table:table-cell table:number-columns-spanned="2"><text:p>a</text:p></table:table-cell>
    <table:covered-table-cell><text:p>z</text:p></table:covered-table-cell>
  </table:table-row>
</table:table>
"##;
/// A drawing with the styles of the vectors and no page yet.
pub fn styled() -> Drawing {
    Drawing::a4().common(COMMON).auto(AUTO)
}

/// A frame of `width` by `height` that holds `table`, with the picture of the table beside it.
pub fn framed(width: &str, height: &str, table: &str) -> String {
    format!(
        r#"<draw:frame draw:layer="layout" svg:x="1cm" svg:y="1cm" svg:width="{width}" svg:height="{height}">{table}<draw:image xlink:href="Pictures/TablePreview1.svm" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#
    )
}

/// The report of a drawing of one page with the table in a frame of this size.
pub fn report_of(width: &str, height: &str, table: &str) -> ReadReport {
    styled().page(&framed(width, height, table)).read().1
}

/// The grid of the only table of a drawing.
pub fn only(report: &ReadReport) -> &Grid {
    match report.tables.as_slice() {
        [one] => &one.grid,
        tables => panic!("{} tables drawn from their cells", tables.len()),
    }
}

/// The grid of the table in a frame of this size.
pub fn grid(width: &str, height: &str, table: &str) -> Grid {
    only(&report_of(width, height, table)).clone()
}

/// Inches as millimetres, to a hundredth.
pub fn mm(inches: f64) -> f64 {
    (inches * 2540.0).round() / 100.0
}

pub fn sizes(tracks: &[f64]) -> Vec<f64> {
    tracks.iter().map(|&size| mm(size)).collect()
}

/// `(row, column, rows, columns)` of each cell.
pub fn places(grid: &Grid) -> Vec<(u32, u32, u32, u32)> {
    grid.cells.iter().map(|c| (c.row, c.column, c.rows_spanned, c.columns_spanned)).collect()
}

/// The fill of a cell: `-` for none, `#rrggbb`, and the transparency after `@` when there is one.
pub fn fill(cell: &GridCell) -> String {
    let Some(fill) = &cell.fill else { return "-".to_owned() };
    let colour = fill.colour.to_lowercase();
    if fill.transparency > 0.0 { format!("{colour}@{:.2}", fill.transparency) } else { colour }
}

pub fn fills(grid: &Grid) -> Vec<String> {
    grid.cells.iter().map(fill).collect()
}

/// The characters of a cell's words.
pub fn words(cell: &GridCell) -> String {
    let Some(text) = &cell.words.text else { return String::new() };
    text.parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(chars) => Some(&**chars),
            TextPart::Fld { text, .. } => Some(&**text),
            _ => None,
        })
        .collect()
}

pub fn all_words(grid: &Grid) -> Vec<String> {
    grid.cells.iter().map(words).collect()
}

fn run_line(pen: &Pen, run: &diacraft_odg::table::Run) -> String {
    let axis = if run.axis == Axis::Down { "down" } else { "across" };
    let mut line = format!("{} {:.2} {axis} {} {}..{}", pen.colour.to_lowercase(), mm(pen.width), run.edge, run.from, run.to);
    if run.offset != 0.0 {
        line.push_str(&format!(" off {:.2}", mm(run.offset)));
    }
    if pen.dash != Default::default() {
        line.push_str(&format!(" {:?}", pen.dash));
    }
    line
}

/// Each run of each pen as `colour width axis edge from..to`, then its offset and dashes when it has them, sorted.
pub fn lines(grid: &Grid) -> Vec<String> {
    let mut lines: Vec<String> = grid.pens.iter().flat_map(|pen| pen.runs.iter().map(move |run| run_line(pen, run))).collect();
    lines.sort();
    lines
}

/// The lines a test expects, sorted as [`lines`] sorts.
pub fn sorted(lines: &[&str]) -> Vec<String> {
    let mut lines: Vec<String> = lines.iter().map(|&l| l.to_owned()).collect();
    lines.sort();
    lines
}
