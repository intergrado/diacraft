//! Scenes inside pictures made in memory.
use std::io::Write as _;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use diacraft_container::png_text::insert;
use diacraft_scenejson::{ErrorKind, ImportError, Limits, picture, write::carrier};
use flate2::{
    Compression,
    write::{GzEncoder, ZlibEncoder},
};

const SVG: &[u8] = b"<svg></svg>";
const TYPE: &[u8] = b"application/vnd.excalidraw+json";
const SCENE: &str = r#"{"type":"excalidraw","name":"宮城 🖋","elements":[]}"#;

fn png() -> Vec<u8> {
    let mut v = Vec::new();
    {
        let mut w = png::Encoder::new(&mut v, 1, 1).write_header().unwrap();
        w.write_image_data(&[27]).unwrap();
    }
    v
}

/// The PNG with a text chunk of the scene's type right after its header.
fn png_of(text: &[u8]) -> Vec<u8> {
    insert(&png(), TYPE, text, 16 << 20).unwrap()
}

/// The comments of a payload, with line ends between them.
fn comments(version: &str, payload: &str) -> String {
    format!("<!-- payload-type:application/vnd.excalidraw+json -->\n{version}\n<!-- payload-start -->\n{payload}\n<!-- payload-end -->")
}

fn svg(version: &str, data: &[u8]) -> Vec<u8> {
    format!("<svg>\n<metadata>\n{}\n</metadata></svg>", comments(version, &STANDARD.encode(data))).into_bytes()
}

/// An envelope whose `encoded` is `encoded` as it stands in the JSON text.
fn envelope(compressed: bool, encoded: &str) -> Vec<u8> {
    format!(r#"{{"version":"1","encoding":"bstring","compressed":{compressed},"encoded":"{encoded}"}}"#).into_bytes()
}

/// Every byte as an escape of its number.
fn escapes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("\\u{b:04X}")).collect()
}

fn zlib(bytes: &[u8]) -> Vec<u8> {
    let mut out = ZlibEncoder::new(Vec::new(), Compression::default());
    out.write_all(bytes).unwrap();
    out.finish().unwrap()
}

fn read(file: &[u8]) -> Result<Vec<u8>, ImportError> {
    picture::find(file).expect("a picture with a scene").decode(&Limits::default())
}

fn refused(file: &[u8], what: &str) {
    let e = read(file).expect_err(what);
    assert_eq!((e.kind, e.class), (ErrorKind::Malformed, "scenejson_picture_damaged"), "{what}: {e}");
    assert_eq!(e.words, "the scene inside the picture is damaged or cut short; the picture itself can be inserted into a drawing", "{what}");
}

#[test]
fn the_writers_two_pictures_carry_the_same_scene() {
    let scene = SCENE.as_bytes();
    for file in [carrier::png(&png(), scene).unwrap(), carrier::svg(SVG, scene).unwrap()] {
        let found = picture::find(&file).expect("a scene");
        assert_eq!(found.decode(&Limits::default()).unwrap(), scene);
        for (limits, class) in [
            (Limits { max_file_bytes: scene.len() - 1, ..Default::default() }, "scenejson_too_large"),
            (Limits { max_live_bytes: 256, ..Default::default() }, "scenejson_out_of_memory"),
        ] {
            let e = found.decode(&limits).unwrap_err();
            assert_eq!(e.class, class);
            assert!(e.words.contains("limit"), "{e}");
        }
    }
}

#[test]
fn plain_scene_before_iend_and_inside_older_metadata() {
    let mut file = png_of(SCENE.as_bytes());
    let chunk: Vec<_> = file.drain(33..33 + TYPE.len() + 13 + SCENE.len()).collect();
    file.splice(file.len() - 12..file.len() - 12, chunk);
    for input in [file, svg("", SCENE.as_bytes()), svg("<!-- payload-version:1 -->", SCENE.as_bytes())] {
        assert_eq!(read(&input).unwrap(), SCENE.as_bytes());
    }
}

/// The source editor wrote the comments straight into the root for years, and reads them as text wherever they stand.
#[test]
fn the_comments_of_an_svg_count_wherever_they_stand() {
    let payload = STANDARD.encode(envelope(true, &escapes(&zlib(SCENE.as_bytes()))));
    let comments = comments("<!-- payload-version:2 -->", &payload);
    let long = "x".repeat(2_048);
    for file in [
        format!("<svg>\n<!-- svg-source:excalidraw -->\n{comments}\n<defs></defs></svg>"),
        format!("<svg><desc>{comments}</desc></svg>"),
        format!("<svg><svg><metadata>{comments}</metadata></svg></svg>"),
        format!("<!DOCTYPE svg [<!ENTITY a \"b\">]><svg>{comments}</svg>"),
        format!("<svg><metadata>x</metadata><metadata>{comments}</metadata></svg>"),
        format!("<svg><image href=\"data:image/png;base64,{long}\"/><{long}/>{comments}</svg>"),
        // The first payload and the first version are the ones.
        format!("<svg>{comments}<!-- payload-version:1 --><!-- payload-start -->e30=<!-- payload-end --></svg>"),
    ] {
        assert_eq!(read(file.as_bytes()).unwrap(), SCENE.as_bytes(), "{}", &file[..60]);
    }
}

#[test]
fn a_picture_that_only_names_the_type_carries_no_scene() {
    let named = "application/vnd.excalidraw+json";
    for file in [
        String::from_utf8(SVG.to_vec()).unwrap(),
        format!("<svg><text>{named}</text></svg>"),
        format!("<svg><text>payload-type:{named}</text></svg>"),
        format!("<svg><!-- payload-type:{named} --><rect/></svg>"),
        format!("<svg><![CDATA[<!-- payload-type:{named} -->]]></svg>"),
        "<svg><!-- payload-start -->e30=<!-- payload-end --></svg>".to_owned(),
    ] {
        assert!(picture::find(file.as_bytes()).is_none(), "{file}");
    }
    assert!(picture::find(&png()).is_none());
}

/// Only the first text chunk is looked at, whatever its keyword, and no chunk of another kind.
#[test]
fn a_png_carries_its_scene_in_its_first_text_chunk_alone() {
    let second = insert(&png_of(SCENE.as_bytes()), b"Software", b"x", 4096).unwrap();
    assert!(picture::find(&second).is_none());
    let first = insert(&insert(&png(), b"Software", b"x", 4096).unwrap(), TYPE, SCENE.as_bytes(), 4096).unwrap();
    assert_eq!(read(&first).unwrap(), SCENE.as_bytes());
    for kind in [b"iTXt", b"zTXt"] {
        let mut other = png_of(SCENE.as_bytes());
        other[37..41].copy_from_slice(kind);
        assert!(picture::find(&other).is_none());
    }
}

#[test]
fn a_carrier_that_is_there_and_damaged_is_refused() {
    let whole = png_of(SCENE.as_bytes());
    let mut checksum = whole.clone();
    checksum[41 + TYPE.len() + 1] ^= 1;
    refused(&checksum, "a wrong checksum");
    refused(&whole[..41 + TYPE.len() + 9], "a PNG cut inside the chunk");
    let mut length = whole;
    length[33..37].fill(255);
    refused(&length, "a chunk longer than the file");

    let version = "<!-- payload-version:2 -->";
    let packed = zlib(SCENE.as_bytes());
    let base64 = STANDARD.encode(envelope(true, &escapes(&packed)));
    for (payload, what) in
        [(&base64[..base64.len() - 6], "a Base64 text cut short"), ("", "no payload"), ("e30=", "an object without a scene"), ("*", "no Base64")]
    {
        refused(format!("<svg>{}</svg>", comments(version, payload)).as_bytes(), what);
    }
    let open = format!("<svg><!-- payload-type:application/vnd.excalidraw+json -->{version}<!-- payload-start -->{base64}</svg>");
    refused(open.as_bytes(), "no end of the payload");

    let library = br#"{"type":"excalidrawlib","version":2,"library":[]}"#;
    for (data, what) in [
        (envelope(true, &escapes(&packed[..packed.len() - 5])), "a stream cut short"),
        (envelope(true, "abc"), "no stream"),
        (envelope(false, r"\u2600"), "a character that is no byte"),
        (envelope(false, r"\x"), "an escape that is none"),
        (envelope(false, r"\u00"), "an escape cut short"),
        (br#"{"compressed":false,"encoded":"{}"}"#.to_vec(), "no encoding"),
        (br#"{"encoding":"base64","compressed":false,"encoded":"{}"}"#.to_vec(), "another encoding"),
        (br#"{"encoding":"bstring","compressed":false,"encoded":5}"#.to_vec(), "a number for the text"),
        (br#"{"encoding":"bstring","encoded":"#.to_vec(), "an envelope cut short"),
        (library.to_vec(), "a library"),
    ] {
        refused(&png_of(&data), what);
        refused(&svg(version, &data), what);
    }
}

#[test]
fn an_envelope_is_read_in_each_of_its_forms() {
    let scene = SCENE.as_bytes();
    let mut gzip = GzEncoder::new(Vec::new(), Compression::default());
    gzip.write_all(scene).unwrap();
    let missing = format!(r#"{{"encoded":"{}","encoding":"bstring"}}"#, escapes(scene));
    for (data, what) in [
        (envelope(true, &escapes(&zlib(scene))), "every byte escaped"),
        (envelope(true, &escapes(&gzip.finish().unwrap())), "a gzip stream"),
        (envelope(false, &escapes(scene)), "not packed"),
        (missing.into_bytes(), "no word of packing"),
    ] {
        for file in [png_of(&data), svg("<!-- payload-version:2 -->", &data), svg("", &data)] {
            assert_eq!(read(&file).unwrap(), scene, "{what}");
        }
    }
    let short = envelope(false, r#"{\"type\":\"excalidraw\",\"a\":\"\/\\b\\f\\n\\r\\t\",\n\t\r\"elements\":[]}"#);
    assert_eq!(read(&png_of(&short)).unwrap(), b"{\"type\":\"excalidraw\",\"a\":\"/\\b\\f\\n\\r\\t\",\n\t\r\"elements\":[]}");
}

/// The first version holds the envelope as UTF-8, and a later one holds one byte to a character.
#[test]
fn a_byte_past_127_is_read_by_the_version() {
    let scene = SCENE.as_bytes();
    let quoted: Vec<u8> = scene.iter().flat_map(|&b| if b == b'"' { vec![b'\\', b] } else { vec![b] }).collect();
    let mut raw = envelope(false, "");
    raw.splice(raw.len() - 2..raw.len() - 2, quoted);
    let utf8: Vec<u8> = raw.iter().flat_map(|&b| char::from(b).to_string().into_bytes()).collect();
    for file in [png_of(&raw), svg("<!-- payload-version:2 -->", &raw), svg("<!-- payload-version:1 -->", &utf8), svg("", &utf8)] {
        assert_eq!(read(&file).unwrap(), scene);
    }
    refused(&svg("", &raw), "bytes that are no UTF-8");
}

#[test]
fn an_older_png_holds_its_scene_as_latin_1() {
    let latin = b"{\"type\":\"excalidraw\",\"name\":\"Caf\xe9\",\"elements\":[]}";
    assert_eq!(read(&png_of(latin)).unwrap(), "{\"type\":\"excalidraw\",\"name\":\"Café\",\"elements\":[]}".as_bytes());
}

#[test]
fn a_base64_text_may_be_broken_into_lines() {
    let text = STANDARD.encode(SCENE);
    let broken: Vec<&str> = text.as_bytes().chunks(20).map(|line| std::str::from_utf8(line).unwrap()).collect();
    let file = format!("<svg>{}</svg>", comments("", &broken.join("\r\n  ")));
    assert_eq!(read(file.as_bytes()).unwrap(), SCENE.as_bytes());
}

/// DiaCraft opens every file it writes: a scene of one repeated letter packs about a thousand to one.
#[test]
fn a_scene_that_packs_far_smaller_comes_back() {
    let large = format!(r#"{{"type":"excalidraw","name":"{}","elements":[]}}"#, "a".repeat(3 << 20));
    for file in [carrier::png(&png(), large.as_bytes()).unwrap(), carrier::svg(SVG, large.as_bytes()).unwrap()] {
        assert!(file.len() < 32 << 10);
        assert!(read(&file).unwrap() == large.as_bytes());
        let found = picture::find(&file).unwrap();
        // The caps hold for what it unpacks to: the bytes of a scene, and the memory to read one in.
        for (limits, class) in [
            (Limits { max_file_bytes: 3 << 20, ..Default::default() }, "scenejson_too_large"),
            (Limits { max_live_bytes: 4 << 20, ..Default::default() }, "scenejson_out_of_memory"),
        ] {
            assert_eq!(found.decode(&limits).unwrap_err().class, class);
        }
    }
}

#[test]
fn every_truncation_and_single_byte_mutation_stays_bounded() {
    let scene = SCENE.as_bytes();
    let limits = Limits { max_file_bytes: 1024, max_live_bytes: 1 << 20, ..Default::default() };
    for mut file in [carrier::png(&png(), scene).unwrap(), carrier::svg(SVG, scene).unwrap()] {
        assert!(picture::find(&file).unwrap().decode(&limits).is_ok());
        for i in 0..file.len() {
            if let Some(found) = picture::find(&file[..i])
                && let Ok(data) = found.decode(&limits)
            {
                assert_eq!(data, scene);
            }
            file[i] ^= 0xff;
            if let Some(found) = picture::find(&file)
                && let Ok(data) = found.decode(&limits)
            {
                assert!(data.len() <= limits.max_file_bytes);
            }
            file[i] ^= 0xff;
        }
    }
}

#[test]
fn a_payload_needs_three_times_its_size_of_memory() {
    let file = png_of(SCENE.as_bytes());
    let found = picture::find(&file).unwrap();
    let need = SCENE.len() as u64 * 3;
    assert!(found.decode(&Limits { max_live_bytes: need, ..Default::default() }).is_ok());
    let e = found.decode(&Limits { max_live_bytes: need - 1, ..Default::default() }).unwrap_err();
    assert_eq!(e.kind, ErrorKind::OutOfMemory, "{e}");
}
