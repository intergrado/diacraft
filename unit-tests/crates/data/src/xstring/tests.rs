use super::*;

#[test]
fn an_underscore_that_would_begin_an_escape_is_written_as_one() {
    assert_eq!(escaped("_x000D_"), "_x005F_x000D_");
    // The second escape begins inside the first one's digits' reach, and both are spelled.
    assert_eq!(escaped("_x0041_x0042_"), "_x005F_x0041_x005F_x0042_");
    for plain in ["", "a_b", "_x12_", "_x00411_", "_xZZZZ_", "x0041_", "_x0041"] {
        assert_eq!(escaped(plain), plain);
    }
}

#[test]
fn a_carriage_return_is_written_as_an_escape() {
    assert_eq!(escaped("a\r\nb"), "a_x000D_\nb");
    // The escape of the return begins with an underscore, which would close an escape that was none before.
    assert_eq!(escaped("_x0041\r"), "_x005F_x0041_x000D_");
}

#[test]
fn an_escape_reads_as_its_character_and_one_that_names_none_stays() {
    assert_eq!(unescaped("a_x000D_b"), "a\rb");
    assert_eq!(unescaped("_x005F_x0041_"), "_x0041_");
    assert_eq!(unescaped("_xd83c__xdf89_"), "\u{1f389}");
    for kept in ["_xFFFE_", "_xFFFF_", "_xD800_", "_xDC00_", "_x12_", "plain"] {
        assert_eq!(unescaped(kept), kept);
    }
    // A high surrogate with no low one stays, and the escape after it is read.
    assert_eq!(unescaped("_xD800__x0041_x"), "_xD800_Ax");
}

/// A person sees the text with a blank where the character stood, and not the code. A tab and the line ends keep their meaning, and a literal escape stays literal.
#[test]
fn an_escape_of_a_control_character_that_xml_does_not_allow_reads_as_one_space() {
    assert_eq!(unescaped("a_x0007_b"), "a b");
    assert_eq!(unescaped("_x0000__x001f_"), "  ");
    assert_eq!(unescaped("_x0009__x000A__x000D_"), "\t\n\r");
    assert_eq!(unescaped("_x005F_x0007_"), "_x0007_");
    // XML allows these two controls.
    assert_eq!(unescaped("_x007F__x0085_"), "\u{7f}\u{85}");
}

#[test]
fn what_is_escaped_reads_back_as_it_was() {
    let pieces = ["", "_", "x", "0041", "_x", "_x005F_", "_x0041_", "_x0041", "\r", "é", "\u{1f389}"];
    for a in pieces {
        for b in pieces {
            for c in pieces {
                let text = [a, b, c, a, b].concat();
                assert_eq!(unescaped(&escaped(&text)), text);
            }
        }
    }
}

/// Every escape there is, alone: it reads as its character once, as a space for a control character that XML 1.0 does not allow, or stays as it is written when it names no other character that
/// XML allows. A text of the escape reads back.
#[test]
fn each_of_the_65536_escapes_reads_as_its_character_or_stays() {
    for unit in 0..=u16::MAX {
        let written = format!("_x{unit:04X}_");
        let named = match unit {
            0x09 | 0x0A | 0x0D => char::from_u32(u32::from(unit)),
            0..=0x1F => Some(' '),
            _ => char::from_u32(u32::from(unit)).filter(|&c| xml_char(c)),
        };
        assert_eq!(unescaped(&written), named.map_or(written.clone(), String::from), "{written}");
        assert_eq!(unescaped(&written.to_lowercase().replace("_X", "_x")), named.map_or(written.to_lowercase(), String::from), "{written}");
        assert_eq!(unescaped(&escaped(&written)), written);
    }
}
