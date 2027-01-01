use super::{LIVE, STENCILS};

/// The bytes the Drawing Aids' hook data takes in the program.
pub(in crate::stencil::hooks) fn table_bytes() -> usize {
    size_of_val(&STENCILS)
        + STENCILS.iter().map(|id| id.len()).sum::<usize>()
        + size_of_val(&LIVE)
        + LIVE.iter().map(|(id, _, _, f)| id.len() + f.len()).sum::<usize>()
}

/// A refresh of a page's fields reads the drawing's masters once and each shape of the page once: it does not look the master of each shape up in the list of masters. Catches a lookup by id for
/// each shape, which costs shapes times masters.
#[test]
fn a_refresh_of_a_pages_fields_reads_the_masters_once_however_many_shapes_use_them() {
    const MASTERS: u32 = 2_000;
    const SHAPES: u32 = 2_000;
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"units": "us"})).unwrap();
    // A master of the Drawing Aids is in the drawing, and no shape of the page is of it.
    s.execute("shape.drop", &serde_json::json!({"master": "title-blocks.date", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
    let mut doc = s.document().unwrap().clone();
    for k in 1..=MASTERS {
        doc.masters.push(std::sync::Arc::new(diacraft_doc::Master { id: 1_000 + k, ..diacraft_doc::Master::default() }));
    }
    let shapes = (1..=SHAPES)
        .map(|id| {
            let mut shape = diacraft_doc::Shape::new(1_000 + id);
            shape.master = Some(1_000 + MASTERS);
            std::sync::Arc::new(shape)
        })
        .collect();
    crate::draw::page_mut(&mut doc, 1).unwrap().shapes = diacraft_doc::ShapeList::from_vec(shapes);
    diacraft_doc::work::reset();
    super::refresh_page(&mut doc, 1);
    let reads = diacraft_doc::work::list_reads();
    let linear = 4 * u64::from(MASTERS + SHAPES);
    assert!(reads <= linear, "{SHAPES} shapes and {MASTERS} masters cost {reads} list elements, more than {linear}");
}
