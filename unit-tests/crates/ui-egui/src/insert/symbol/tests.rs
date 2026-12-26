use super::*;

/// **No character of a set is a box** in the interface's own text: each is laid out in the monospace family under the policy that panics for a character no face has (the
/// default draws a box, which a test would not see).
#[test]
fn every_character_of_every_set_is_drawn_by_the_bundled_monospace_faces() {
    let ctx = egui::Context::default();
    ctx.set_fonts(crate::fonts::font_definitions());
    ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Panic);
    let mut missing = String::new();
    let mut out = ctx.run_pass(egui::RawInput::default(), |ctx| {
        for (_, chars) in SETS {
            for c in chars.chars() {
                let id = egui::FontId::monospace(14.0);
                let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    ctx.fonts_mut(|f| f.layout_no_wrap(c.to_string(), id, Default::default()));
                }));
                if drawn.is_err() {
                    missing.push(c);
                }
            }
        }
    });
    // The pass made textures for the glyphs it laid out; they have no window to go to.
    out.textures_delta.clear();
    assert_eq!(missing, "", "characters of the sets that the bundled faces cannot draw");
}

/// Every set holds characters, no set repeats one, and no character is a control or a format mark: a symbol is something a person can see.
#[test]
fn the_sets_hold_visible_characters_once_each() {
    for (name, chars) in SETS {
        assert!(!chars.is_empty(), "{name}");
        let mut seen: Vec<char> = chars.chars().collect();
        let n = seen.len();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), n, "{name}: a character twice");
        assert!(chars.chars().all(|c| !c.is_control() && !c.is_whitespace()), "{name}");
    }
}

/// The grid draws a character of a set with the face shown, or with another that has it: the bundled faces, which every machine has, cover them all.
#[test]
fn every_character_of_every_set_has_a_bundled_face() {
    let db = diacraft_fonts::FontDb::bundled();
    let missing: String = SETS.iter().flat_map(|set| set.1.chars()).filter(|&c| db.covering(&[c]).is_none()).collect();
    assert_eq!(missing, "");
}

#[test]
fn a_code_is_read_as_hexadecimal_with_or_without_its_prefix() {
    use super::code::{Refusal, read_code};
    for (typed, read) in [
        ("20ac", Ok('\u{20AC}')),
        ("20AC", Ok('\u{20AC}')),
        (" U+20AC ", Ok('\u{20AC}')),
        ("u+1f600", Ok('\u{1F600}')),
        ("41", Ok('A')),
        ("00000041", Ok('A')),
        ("20", Ok(' ')),
        ("4E2D", Ok('\u{4E2D}')),
        ("", Err(Refusal::NoNumber)),
        ("U+", Err(Refusal::NoNumber)),
        ("xyz", Err(Refusal::NoNumber)),
        ("20 ac", Err(Refusal::NoNumber)),
        ("+41", Err(Refusal::NoNumber)),
        ("000000041", Err(Refusal::NoNumber)),
        ("D800", Err(Refusal::HalfPair(0xD800))),
        ("dfff", Err(Refusal::HalfPair(0xDFFF))),
        ("110000", Err(Refusal::PastLast(0x11_0000))),
        ("FFFFFFFF", Err(Refusal::PastLast(u32::MAX))),
    ] {
        assert_eq!(read_code(typed), read, "{typed:?}");
    }
}

#[test]
fn each_refusal_is_said_with_the_code_and_the_font() {
    use super::code::Refusal;
    assert_eq!(Refusal::NotInFont('\u{4E2D}').words("Carlito"), "U+4E2D is not in Carlito");
    assert_eq!(Refusal::NothingToShow(' ').words("Carlito"), "U+0020 has nothing to show");
    assert_eq!(Refusal::HalfPair(0xD800).words("Carlito"), "U+D800 is half of a surrogate pair, not a character");
    assert_eq!(Refusal::PastLast(0x11_0000).words("Carlito"), "U+110000 is past the last character, U+10FFFF");
    assert_eq!(Refusal::NoNumber.words("Carlito"), "That is no character code: use hexadecimal digits, such as 00A9");
}

#[test]
fn the_keys_move_the_choice_and_never_leave_the_grid() {
    use super::keys::moved;
    use egui::Key;
    // 25 cells, 10 to a row, 2 rows to a page.
    for (key, from, to) in [
        (Key::ArrowRight, None, Some(0)),
        (Key::End, None, Some(24)),
        (Key::ArrowLeft, Some(0), Some(0)),
        (Key::ArrowRight, Some(4), Some(5)),
        (Key::ArrowRight, Some(24), Some(24)),
        (Key::ArrowUp, Some(3), Some(3)),
        (Key::ArrowUp, Some(13), Some(3)),
        (Key::ArrowDown, Some(13), Some(23)),
        (Key::ArrowDown, Some(17), Some(17)),
        (Key::PageDown, Some(1), Some(21)),
        (Key::PageDown, Some(21), Some(24)),
        (Key::PageUp, Some(21), Some(1)),
        (Key::PageUp, Some(5), Some(0)),
        (Key::Home, Some(12), Some(0)),
        (Key::End, Some(12), Some(24)),
        (Key::Tab, Some(1), None),
    ] {
        assert_eq!(moved(key, from, 25, 10, 2), to, "{key:?} from {from:?}");
    }
    assert_eq!(moved(Key::Home, None, 0, 10, 2), None, "an empty grid");
}
