use super::*;
use crate::files::save_kinds::{extension_of, kind_of};

/// Letters of one to four bytes, one of them read from right to left: the cut falls inside each at some length.
const LETTERS: [&str; 4] = ["x", "é", "\u{5d0}", "\u{1f600}"];

/// The name the rule makes of `name`.
fn safe_name(name: &str) -> String {
    written(name).0
}

#[test]
fn a_name_is_one_file_name_and_never_a_path() {
    assert_eq!(safe_name("plan.vsdx"), "plan.vsdx");
    assert_eq!(safe_name("../../etc/passwd"), ".._.._etc_passwd");
    assert_eq!(safe_name("a\\b/c.odg"), "a_b_c.odg");
    assert_eq!(safe_name("tab\there\u{0}.diacraft"), "tab_here_.diacraft");
    assert_eq!(safe_name(""), "file");
    assert_eq!(safe_name("..."), "file");
    assert_eq!(safe_name("   "), "file");
    assert_eq!(safe_name("  x.png  "), "x.png");
}

#[test]
fn a_long_name_is_cut_in_its_stem_and_keeps_its_extension() {
    let long = format!("{}.vsdx", "é".repeat(400));
    let name = safe_name(&long);
    assert!(name.len() <= NAME_BYTES, "{}", name.len());
    assert!(name.ends_with(".vsdx"), "{name}");
    assert!(name.starts_with('é'));
    let no_extension = safe_name(&"x".repeat(1000));
    assert_eq!(no_extension.len(), NAME_BYTES);
    let odd_dot = safe_name(&format!("{}.{}", "y".repeat(300), "z".repeat(100)));
    assert!(odd_dot.len() <= NAME_BYTES, "a long 'extension' is no extension: {}", odd_dot.len());
}

#[test]
fn a_long_image_name_keeps_the_type_that_embeds_the_drawing() {
    for extension in ["drawio.svg", "DRAWIO.PNG", "excalidraw.png", "Excalidraw.Svg"] {
        let name = safe_name(&format!("{}.{extension}", "é".repeat(100)));
        assert!(name.len() <= NAME_BYTES);
        assert_eq!(extension_of(&name), Some(extension));
    }
}

#[test]
fn two_places_for_one_name_are_two_paths() {
    let (a, b) = (place("plan.vsdx"), place("plan.vsdx"));
    assert_ne!(a, b);
    assert_eq!(a.file_name().and_then(|n| n.to_str()), Some("plan.vsdx"));
    assert_eq!(b.extension().and_then(|n| n.to_str()), Some("vsdx"));
    assert!(a.starts_with("/web/"));
    assert_eq!(a.components().count(), 4, "the root, `web`, a number and the name: {a:?}");
}

#[test]
fn a_cut_name_has_the_type_of_the_whole_name_wherever_the_cut_falls() {
    for middle in [".drawio-final", ".DrawIO final", ".excalidraw.", ".drawio.excalidraw_", ".svg copy"] {
        for extension in ["svg", "PNG", "drawio.svg", "Excalidraw.PNG", "vsdx", "diacraft-template"] {
            for letter in LETTERS {
                for before in 0..=NAME_BYTES / letter.len() {
                    let whole = format!("{}{middle}{}.{extension}", letter.repeat(before), "z".repeat(NAME_BYTES));
                    let name = safe_name(&whole);
                    assert!(name.len() <= NAME_BYTES, "{} bytes of {whole}", name.len());
                    assert_eq!(extension_of(&name), Some(extension), "{name}");
                    assert_eq!(safe_name(&name), name, "a second cut changes nothing");
                }
            }
        }
    }
}

#[test]
fn a_cut_gives_no_type_to_a_name_that_had_none() {
    for middle in [".svg", ".drawio.svg", ".excalidraw.png", ".vsdx", ".diacraft"] {
        for before in 0..NAME_BYTES {
            let name = safe_name(&format!("{}{middle} and the words of a long sentence{}", "x".repeat(before), "z".repeat(NAME_BYTES)));
            assert!(name.len() <= NAME_BYTES);
            let made = extension_of(&name).unwrap_or_default();
            assert!(kind_of(made).is_none() && !["svg", "png", "excalidraw.png"].contains(&made), "{name}");
        }
    }
}

#[test]
fn a_huge_name_and_one_of_marks_alone_are_cut_to_a_name() {
    assert_eq!(safe_name(&"x".repeat(1_000_000)).len(), NAME_BYTES);
    let marks = safe_name(&"/\\\u{0}\n".repeat(1_000));
    assert_eq!(marks, "_".repeat(NAME_BYTES));
    // A cut that leaves only dots would leave no name.
    let dots = safe_name(&format!("{}{}", ".".repeat(NAME_BYTES), "z".repeat(NAME_BYTES)));
    assert!(dots.len() == NAME_BYTES && dots.ends_with("._"), "{dots}");
    let blanks = safe_name(&format!("a{}{}", " ".repeat(NAME_BYTES), "z".repeat(NAME_BYTES)));
    assert_eq!(blanks, "a", "no space at the end of a cut name");
}

#[test]
fn what_the_rule_changes_of_a_name_is_told_and_spaces_at_its_ends_are_no_change() {
    assert_eq!(written("plan.vsdx"), ("plan.vsdx".to_owned(), NameChange::default()));
    assert_eq!(written("  plan.vsdx  "), ("plan.vsdx".to_owned(), NameChange::default()));
    assert_eq!(written("a/b\\c.odg"), ("a_b_c.odg".to_owned(), NameChange { cut: false, replaced: true }));
    assert_eq!(written("..."), ("file".to_owned(), NameChange { cut: false, replaced: true }));
    // An emoji of four bytes and letters read from right to left, where the cut falls inside one.
    let emoji = format!("{}\u{1f600}\u{1f600}", "a".repeat(NAME_BYTES - 2));
    assert_eq!(written(&emoji), ("a".repeat(NAME_BYTES - 2), NameChange { cut: true, replaced: false }));
    let hebrew = format!("a{}", "\u{5d0}".repeat(100));
    assert_eq!(written(&hebrew), (format!("a{}", "\u{5d0}".repeat(79)), NameChange { cut: true, replaced: false }));
    let both = format!("a/{}", "\u{1f600}".repeat(100));
    let (name, change) = written(&both);
    assert_eq!((name, change), (format!("a_{}", "\u{1f600}".repeat(39)), NameChange { cut: true, replaced: true }));
}

#[test]
fn a_place_keeps_what_was_changed_of_its_name_and_no_other_path_is_changed() {
    for name in ["plan.vsdx", "a/b.vsdx"] {
        assert_eq!(change_of(&place(name)), written(name).1, "{name}");
    }
    assert_eq!(change_of(&place(&"x".repeat(1000))), NameChange { cut: true, replaced: false });
    assert_eq!(change_of(&place(&format!("/{}", "x".repeat(1000)))), NameChange { cut: true, replaced: true });
    // A path that `place` did not make has nothing changed, whatever its folders are called.
    for path in ["/web/plan.vsdx", "/web/12/sub/plan.vsdx", "/home/x/12c/plan.vsdx", "/home/x/crate/plan.vsdx", "plan.vsdx", ""] {
        assert_eq!(change_of(Path::new(path)), NameChange::default(), "{path}");
    }
}
