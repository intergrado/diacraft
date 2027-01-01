use super::*;

fn failure(shape: &str, more: u64, kind: Original, stays_in_file: bool) -> Failure {
    Failure {
        shape: shape.to_owned(),
        more,
        kind,
        stays_in_file,
        media: Arc::new(Media { part: Arc::from(""), content_type: Arc::from("image/svg+xml"), bytes: Arc::from(&b"<picture/>"[..]) }),
    }
}

#[test]
fn a_vsdx_note_says_whether_the_part_stays_in_the_file_or_rides_as_diacrafts_data() {
    let in_file = failure("Picture 1", 0, Original::Svg, true);
    assert_eq!(
        vsdx_words(&[in_file]).collect::<Vec<String>>(),
        vec![
            "the picture of Picture 1 could not be drawn for a VSDX file: its SVG stays in the file as it was, and other programs may show it"
                .to_owned()
        ]
    );
    let in_data = failure("Picture 2", 1, Original::Webp, false);
    assert_eq!(
        vsdx_words(&[in_data]).collect::<Vec<String>>(),
        vec!["the picture of Picture 2 and 1 more shape could not be drawn for a VSDX file: its WebP rides as DiaCraft's own data".to_owned()]
    );
}
