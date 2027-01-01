use serde_json::json;

use super::*;

#[test]
fn a_clear_color_is_all_zero_and_a_color_reads_back_as_written() {
    assert_eq!(one(&json!("#12ab34")), Some([0x12, 0xAB, 0x34, 255]));
    assert_eq!(one(&json!("#12AB3480")), Some([0x12, 0xAB, 0x34, 0x80]));
    assert_eq!(one(&json!("#12AB3400")), Some([0; 4]), "a clear color says nothing more");
    assert_eq!(one(&Value::Null), Some([0; 4]));
    assert_eq!(colour(&[0x12, 0xAB, 0x34, 255]), json!("#12AB34"));
    assert_eq!(colour(&[0x12, 0xAB, 0x34, 1]), json!("#12AB3401"));
    assert_eq!(colour(&[9, 9, 9, 0]), Value::Null);
}

#[test]
fn anything_else_is_no_color() {
    for text in ["red", "#12345", "#1234567", "#123456789", "123456", "#12345g", "#ａｂｃｄｅｆ", ""] {
        assert_eq!(one(&json!(text)), None, "{text}");
    }
    assert_eq!(one(&json!(255)), None);
    assert_eq!(one(&json!([0, 0, 0])), None);
}
