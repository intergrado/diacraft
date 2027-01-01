use diacraft_doc::{Cell, CellName, Document, Sheet, Value as CellValue};
use serde_json::{Value, json};
pub fn rect(id: &str, x: f64, y: f64, w: f64, h: f64) -> Value {
    json!({"id":id,"type":"rectangle","x":x,"y":y,"width":w,"height":h})
}
pub fn encoded(elements: &[Value]) -> Vec<u8> {
    serde_json::to_vec(&json!({"type":"excalidraw","version":2,"elements":elements})).unwrap()
}
/// The drawing that a scene with nothing in it makes: a new one, whose page takes no line jumps, since the scene's program draws none.
pub fn blank_scene_drawing() -> Document {
    let mut doc = Document::new_blank();
    let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let code = Cell::constant(CellValue::from_number(0.0).unwrap());
    std::sync::Arc::make_mut(&mut page.sheet).cells.insert(CellName::new("LineJumpCode"), code);
    doc
}
pub fn cell(sheet: &Sheet, name: &str) -> f64 {
    sheet.cells.get(name).unwrap().value.as_ref().unwrap().number().unwrap()
}
pub fn page_number(doc: &Document, name: &str) -> f64 {
    cell(&doc.pages.get(0).unwrap().sheet, name)
}
pub fn number(doc: &Document, shape: u32, name: &str) -> f64 {
    cell(&doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == shape).unwrap().sheet, name)
}
