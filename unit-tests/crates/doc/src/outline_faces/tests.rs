use super::*;

const BLUE: [u8; 3] = [0x72, 0x9f, 0xcf];
const WHITE: [u8; 3] = [0xff; 3];
const BLACK: [u8; 3] = [0; 3];
const RED: [u8; 3] = [0xc9, 0x21, 0x1e];

fn hex(channels: [u8; 3]) -> String {
    let [r, g, b] = channels;
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// The table.
#[test]
fn a_type_shades_a_colour_as_the_table_says() {
    let table = [
        (20, ["#8bb0d9", "#ffffff", "#333333", "#d44644"]),
        (40, ["#a5c3e2", "#ffffff", "#666666", "#df6f6d"]),
        (-20, ["#5b7fa6", "#cccccc", "#000000", "#a11a18"]),
        (-40, ["#445f7c", "#999999", "#000000", "#791412"]),
        (0, ["#729fcf", "#ffffff", "#000000", "#c9211e"]),
    ];
    for (percent, expected) in table {
        let shade = Shade { percent, by_letter: false };
        assert_eq!([BLUE, WHITE, BLACK, RED].map(|c| hex(shade.of_channels(c))), expected, "{percent}");
    }
}

/// The four letters.
#[test]
fn a_letter_shades_a_colour_and_cuts_it_to_a_whole_number() {
    for (percent, expected) in [(-40, "#445f7c"), (-20, "#5b7fa5"), (40, "#aac5e2"), (20, "#8eb2d8"), (0, "#729fcf")] {
        assert_eq!(hex(Shade { percent, by_letter: true }.of_channels(BLUE)), expected, "{percent}");
    }
}

#[test]
fn every_shade_of_every_grey_is_on_its_side_of_the_fill() {
    for by_letter in [false, true] {
        for percent in -100..=100_i8 {
            for grey in 0..=255_u8 {
                let [shaded, _, other] = Shade { percent, by_letter }.of_channels([grey, 255, grey]);
                assert_eq!(shaded, other);
                assert!(if percent < 0 { shaded <= grey } else { shaded >= grey }, "{percent} of {grey}: {shaded}");
            }
        }
    }
    // A shade no file says is the nearest one there is.
    assert_eq!(Shade { percent: i8::MIN, by_letter: false }.of_channels(BLUE), BLACK);
    assert_eq!(Shade { percent: i8::MAX, by_letter: true }.of_channels(BLUE), WHITE);
}

#[test]
fn the_list_of_the_row_reads_back() {
    let plain = |set, percent| Some(Face { set, shade: Shade { percent, by_letter: false } });
    let lettered = |set, percent| Some(Face { set, shade: Shade { percent, by_letter: true } });
    for (faces, text) in [
        (vec![plain(1, 0), plain(2, 20), plain(3, -20)], "1,0;2,20;3,-20"),
        (vec![None, plain(1, 0), plain(1, 0), plain(2, 20)], "-;1,0;1,0;2,20"),
        (vec![lettered(1, 0), lettered(2, -40)], "1,0,letter;2,-40,letter"),
    ] {
        assert_eq!(faces_text(&faces), text);
        assert_eq!(read_faces(text, faces.len()), Some(faces));
    }
}

#[test]
fn a_text_that_is_no_list_for_the_sections_does_not_read() {
    for (text, sections) in [
        ("1,0;2,20", 3),
        ("1,0;2,20;3,-20", 2),
        ("", 0),
        ("", 1),
        ("1", 1),
        ("0,0", 1),
        ("+1,0", 1),
        ("1,+20", 1),
        ("1,--20", 1),
        ("1,-", 1),
        ("1,101", 1),
        ("1,-101", 1),
        ("1,128", 1),
        ("1,20,", 1),
        ("1,20,word", 1),
        ("1,20,letter,", 1),
        ("70000,0", 1),
        ("1,0; 2,20", 2),
        ("--", 1),
        ("1,0;", 2),
    ] {
        assert_eq!(read_faces(text, sections), None, "{text:?} for {sections}");
    }
}
