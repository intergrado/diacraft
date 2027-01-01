//! What a call for the pictures of a folder costs.

use serde_json::{Value, json};

use crate::Session;
use crate::io::import::photo_folder::PassedOver;
use crate::tally::draw::picture_walks;

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// The pictures of the drawing are looked up once for the whole call, not once for each picture: 500 pictures would walk the drawing 500 times.
#[test]
fn many_pictures_walk_the_drawing_once() {
    let folder = std::env::temp_dir().join(format!("diacraft-engine-walks-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    for n in 0..4_u32 {
        let x = 1.5 + 2.0 * f64::from(n);
        let id = run(&mut s, "shape.drop", json!({"master": "orgchart.manager", "page": 1, "x": x, "y": 5.0}))["id"].clone();
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Name", "value": format!("P{n}")}));
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, 1, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().unwrap().write_image_data(&[n as u8, 0, 0, 255]).unwrap();
        std::fs::write(folder.join(format!("P{n}.png")), bytes).unwrap();
    }
    let before = picture_walks();
    let answer = run(&mut s, "orgchart.pictures_from_folder", json!({"folder": folder}));
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(answer["given"], 4, "{answer}");
    assert_eq!(picture_walks() - before, 1);
}

/// The notes of pictures kept and not drawn and of files not used, for 0, 1, 2 and 1,000 of each.
#[test]
fn the_notes_of_a_folder_of_pictures_are_the_words_of_their_counts() {
    let said = |n: usize| {
        let photos = super::Photos { not_used: n, ..super::Photos::default() };
        super::notes(&photos, &super::Done { held: n, ..super::Done::default() })
    };
    assert_eq!(said(0), Vec::<String>::new());
    assert_eq!(
        said(1),
        [
            "1 picture is kept and not drawn: its position's picture frame has no size, as the Vacancy's",
            "1 file was not used: another file of the same name was",
        ]
    );
    for n in [2, 1000] {
        assert_eq!(
            said(n),
            [
                format!("{n} pictures are kept and not drawn: their positions' picture frames have no size, as the Vacancy's"),
                format!("{n} files were not used: other files of the same names were"),
            ]
        );
    }
}

#[test]
fn passed_over_counts_files_and_positions_apart() {
    let photos =
        super::Photos { passed_over: vec![PassedOver { what: "a.png".to_owned(), why: "not a picture".to_owned() }], ..super::Photos::default() };
    let refused: Vec<(u32, String)> = (1..=80).map(|id| (id, "locked".to_owned())).collect();
    let done = super::Done { refused, ..super::Done::default() };
    let answer = super::answer(1, &photos, &done);
    assert_eq!(answer["passed_over"]["count"].as_u64(), Some(81), "{answer}");
    assert_eq!(answer["passed_over"]["files"].as_u64(), Some(1), "{answer}");
    assert_eq!(answer["passed_over"]["positions"].as_u64(), Some(80), "{answer}");
    assert_eq!(answer["passed_over"]["first"].as_array().map(Vec::len), Some(50), "{answer}");
}
