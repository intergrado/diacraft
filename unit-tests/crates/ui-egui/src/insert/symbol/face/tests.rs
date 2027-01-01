use super::*;

/// A read of a font the dialog has left answers late; its answer is not the font's shown now.
#[test]
fn an_answer_for_a_font_left_behind_is_dropped() {
    let ctx = egui::Context::default();
    let mut reader = FaceReader::new();
    let first = reader.next_number("One");
    let second = reader.next_number("Two");
    reader.sender.send((first, FaceData::empty())).unwrap();
    reader.poll(&ctx);
    assert!(reader.reading(), "the answer for the first font is not the second's");
    assert!(reader.data().is_none());
    reader.sender.send((second, FaceData::empty())).unwrap();
    reader.poll(&ctx);
    assert!(!reader.reading());
    assert!(reader.data_for("Two").is_some());
    assert!(reader.data_for("One").is_none());
}
