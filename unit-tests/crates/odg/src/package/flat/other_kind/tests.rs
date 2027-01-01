use super::OtherKind;

#[test]
fn a_media_type_and_a_body_element_name_the_same_kinds() {
    let media = |rest: &str| format!("application/vnd.oasis.opendocument.{rest}");
    assert_eq!(OtherKind::of_media_type(&media("presentation")), Some(OtherKind::Presentation));
    assert_eq!(OtherKind::of_media_type(&media("presentation-template")), Some(OtherKind::Presentation));
    assert_eq!(OtherKind::of_media_type(&media("spreadsheet-flat-xml")), Some(OtherKind::Spreadsheet));
    assert_eq!(OtherKind::of_media_type(&media("text-master")), Some(OtherKind::Text));
    assert_eq!(OtherKind::of_media_type(&media("graphics")), None);
    assert_eq!(OtherKind::of_media_type(&media("graphics-template")), None);
    assert_eq!(OtherKind::of_media_type("text/plain"), None);
    assert_eq!(OtherKind::of_name("office:presentation"), Some(OtherKind::Presentation));
    assert_eq!(OtherKind::of_name("office:drawing"), None);
    assert_eq!(OtherKind::of_name(&media("chart")), Some(OtherKind::Chart));
}
