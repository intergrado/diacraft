//! The gauge of a book file, built in code, and a day to read it on.
//!
//! A group G with the date `Joined` and three cells that follow `DOCLASTSAVE()` (`Tenure`, `Shown` and `Share`), a member T whose text is one field that shows `Shown`, and a member N whose
//! `Angle` is the needle's end, read from `Share`. Each cell holds the number of the day the master was saved, 2020-03-14, as its cache. A drawing saved on the day of the clock, 2030-04-05,
//! draws the day's numbers: the field shows `10.3` and not the master's `0.2`.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};

use crate::stencil::store::stencil_open::{CT_STENCIL, LOOK, box_cells, ids};

/// 2030-04-05 12:00 UTC.
pub(crate) const NOW: i64 = 1_901_620_800;
pub(crate) const NOW_TEXT: &str = "2030-04-05T12:00:00Z";

/// The core properties of a package last saved at `modified`.
pub(crate) fn core(modified: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dcterms:modified xsi:type="dcterms:W3CDTF">{modified}</dcterms:modified></cp:coreProperties>"#
    )
}

/// A session whose clock is the day the gauge is read on.
pub(crate) fn session() -> Session {
    let mut s = Session::isolated();
    s.pin_clock(Some(NOW));
    s
}

/// The master's shape: the gauge group (5) and its members, T (6) and N (7). `member` is more XML of T.
fn gauge_shape(member: &str) -> String {
    let group = format!(
        r#"{LOOK}{}<Section N="Property"><Row N="Joined"><Cell N="Value" V="2020-01-01T00:00:00" U="DATE"/></Row>
<Row N="Tenure"><Cell N="Value" V="0.2" F="(DOCLASTSAVE()-Prop.Joined)/365.25ED"/></Row></Section>
<Section N="User"><Row N="Shown"><Cell N="Value" V="0.2" U="STR" F="FORMAT(Prop.Tenure,&quot;0.0&quot;)"/></Row>
<Row N="Share"><Cell N="Value" V="0.02" F="MIN(1,MAX(0,Prop.Tenure/10))"/></Row></Section>
<Shapes>{}{}</Shapes>"#,
        box_cells(2.0, 2.0),
        shape_with(
            6,
            r#" Type="Shape""#,
            &format!(
                r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="0.4"/>
<Section N="Field"><Row IX="0"><Cell N="Value" V="0.2" U="STR" F="Sheet.5!User.Shown"/></Row></Section>{member}<Text><fld IX="0">0.2</fld></Text>"#
            )
        ),
        shape_with(
            7,
            r#" Type="Shape""#,
            &format!(r#"{}<Cell N="Angle" V="1.2566370614359172" U="DEG" F="75DEG-Sheet.5!User.Share*150DEG"/>"#, box_cells(0.8, 0.1))
        ),
    );
    shape_with(5, r#" Type="Group""#, &group)
}

/// The stencil, saved on 2020-03-14.
pub(crate) fn gauge_stencil() -> Vec<u8> {
    VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .core(&core("2020-03-14T00:00:00Z"))
        .master(MasterSpec::new(1, "Gauge").attrs(&ids(31, 32)).shapes(&gauge_shape("")))
        .page(PageSpec::new(1, "Page-1").without_part())
        .build()
}

/// The `ID`s of the instance `n` of a gauge drawing: the group, then its members T and N.
pub(crate) fn gauge_ids(n: u32) -> [u32; 3] {
    let group = 10 + 3 * n;
    [group, group + 1, group + 2]
}

/// A drawing last saved at the moment of the test, with one instance of the gauge (10) whose members are 11 and 12, and **no cell of its own**; `own` is more cells of the group.
pub(crate) fn gauge_file(own: &str) -> Vec<u8> {
    gauges_file(1, own, "")
}

/// A drawing of `count` instances of the gauge (their `ID`s are [`gauge_ids`]), as [`gauge_file`], with `member` as more XML of the master's member T.
pub(crate) fn gauges_file(count: u32, own: &str, member: &str) -> Vec<u8> {
    let instances: String = (0..count)
        .map(|n| {
            let [group, t, needle] = gauge_ids(n);
            let members =
                format!("{}{}", shape_with(t, r#" Type="Shape" MasterShape="6""#, ""), shape_with(needle, r#" Type="Shape" MasterShape="7""#, ""));
            shape_with(
                group,
                r#" Type="Group" Master="1""#,
                &format!(r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/>{own}<Shapes>{members}</Shapes>"#),
            )
        })
        .collect();
    VsdxBuilder::new()
        .core(&core(NOW_TEXT))
        .master(MasterSpec::new(1, "Gauge").shapes(&gauge_shape(member)))
        .page(PageSpec::new(1, "Page-1").shapes(&instances))
        .build()
}
