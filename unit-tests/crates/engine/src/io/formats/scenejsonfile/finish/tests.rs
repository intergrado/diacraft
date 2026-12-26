use super::*;
#[test]
fn finish_respects_process_reservation() {
    let bytes = diacraft_testkit::scenejson::encoded(&[diacraft_testkit::scenejson::rect("a", 0., 0., 96., 48.)]);
    let mut read = diacraft_scenejson::read(&bytes, &Default::default()).unwrap();
    let model = diacraft_sheetxml::model::held_bytes_of([&read.doc], u64::MAX);
    let e = finish(&mut read.doc, &mut read.report, model).unwrap_err();
    assert_eq!(e.class, "scenejson_out_of_memory");
    assert!(e.words.contains("memory"));
}
#[test]
fn missing_font_notes_count_text_shapes_not_font_families() {
    use std::sync::Arc;
    let mut a = diacraft_testkit::scenejson::rect("a", 0., 0., 96., 96.);
    a["type"] = serde_json::json!("text");
    a["text"] = serde_json::json!("first");
    a["fontFamily"] = serde_json::json!(1);
    let mut z = a.clone();
    z["id"] = serde_json::json!("z");
    let mut r = diacraft_scenejson::read(&diacraft_testkit::scenejson::encoded(&[a, z]), &Default::default()).unwrap();
    let name = "DiaCraftTestUnavailableFamily918341";
    assert!(!diacraft_fonts::FontDb::bundled().has_family(name));
    Arc::make_mut(&mut r.doc.fonts).get_mut(0).unwrap().name_u = Arc::from(name);
    for i in 0..2 {
        let shape = Arc::make_mut(r.doc.pages.get_mut(0).unwrap()).shapes.get_mut(i).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
        let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Character").unwrap();
        let row = Arc::make_mut(Arc::make_mut(section).rows.get_mut(0).unwrap());
        row.cells.insert(diacraft_doc::CellName::new("Font"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(name)));
    }
    finish(&mut r.doc, &mut r.report, u64::MAX).unwrap();
    assert_eq!(r.report.notes["scenejson_font_substituted"].count, 2);
}

#[test]
fn a_scene_whose_memo_does_not_fit_is_refused_before_a_page_is_worked_out() {
    let rects: Vec<_> = (0..40).map(|i| diacraft_testkit::scenejson::rect(&format!("r{i}"), f64::from(i) * 100., 0., 96., 48.)).collect();
    let mut read = diacraft_scenejson::read(&diacraft_testkit::scenejson::encoded(&rects), &Default::default()).unwrap();
    let model = diacraft_sheetxml::model::held_bytes_of([&read.doc], u64::MAX);
    let pages = read.doc.pages.iter().map(|page| page.id);
    let memo = pages.map(|id| diacraft_calc::commit_scratch_estimate(&read.doc, diacraft_calc::Scope::Page(id))).max().unwrap();
    assert!(memo > 0);
    let before = read.doc.clone();
    diacraft_calc::work::reset();
    // The drawing itself fits, and its memo does not.
    let e = finish(&mut read.doc, &mut read.report, model + memo - 1).unwrap_err();
    assert_eq!(e.class, "scenejson_out_of_memory");
    assert!(e.words.contains("memory"), "{}", e.words);
    assert_eq!(diacraft_calc::work::steps(), 0, "no cell was worked out");
    assert_eq!(read.doc, before);
}

#[test]
fn a_scene_with_more_to_remember_than_there_is_room_for_is_worked_out_in_parts() {
    use crate::drawiofile::room::part_in;
    let place = |i: u32| (f64::from(i % 100) * 120., f64::from(i / 100) * 90.);
    let rects: Vec<_> = (0..10_500).map(|i| diacraft_testkit::scenejson::rect(&format!("r{i}"), place(i).0, place(i).1, 96., 48.)).collect();
    let mut read = diacraft_scenejson::read(&diacraft_testkit::scenejson::encoded(&rects), &Default::default()).unwrap();
    let model = diacraft_sheetxml::model::held_bytes_of([&read.doc], u64::MAX);
    let page = read.doc.pages.get(0).unwrap().id;
    let memo = diacraft_calc::commit_scratch_estimate(&read.doc, diacraft_calc::Scope::Page(page));
    let left = 2 * part_in(0);
    assert!(left < memo, "the page is estimated at {memo} bytes and {left} are left beside the model");
    let mut free = read.doc.clone();
    finish(&mut free, &mut read.report, u64::MAX).unwrap();
    finish(&mut read.doc, &mut read.report, model + left).unwrap();
    assert_eq!(read.doc, free);
}
