#[path = "../../../../crates/scenejson/fuzz/src/lib.rs"]
mod recipes;
use diacraft_scenejson::write;
#[test]
fn generated_read_and_relationship_seeds() {
    for seed in 0..128u8 {
        let input = (0..64).map(|i| seed.wrapping_mul(17).wrapping_add(i)).collect::<Vec<_>>();
        recipes::exercise_read(&input);
        recipes::exercise_relationships(&input);
    }
    for input in [b"".as_slice(), b"{", br#"{"type":"excalidraw","version":2,"elements":[]}"#] {
        recipes::exercise_read(input);
    }
}
/// The two pictures with a scene, whole, and with a byte changed or the end cut at each place.
#[test]
fn generated_picture_seeds() {
    let scene = br#"{"type":"excalidraw","version":2,"elements":[]}"#;
    let svg = write::carrier::svg(b"<svg></svg>", scene).unwrap();
    let png = write::carrier::png(&super::images::png(), scene).unwrap();
    for mut file in [png, svg] {
        recipes::exercise_read(&file);
        for at in 0..file.len() {
            recipes::exercise_read(&file[..at]);
            file[at] ^= 0x15;
            recipes::exercise_read(&file);
            file[at] ^= 0x15;
        }
    }
}
#[test]
fn recipe_has_a_verified_valid_seed() {
    let result = recipes::seed_document();
    assert_eq!(result.pages.get(0).unwrap().shapes.len(), 1);
}
