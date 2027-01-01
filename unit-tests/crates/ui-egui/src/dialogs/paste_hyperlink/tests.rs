use super::*;

/// The files come before the text a file manager puts beside them, and DiaCraft's shapes before both. A list of files is read for its first name alone.
#[test]
fn the_shapes_come_first_then_the_files_then_the_text() {
    use PasteFormat::{Files, FirstFile, Png, Shapes, Text};
    for (held, read) in [
        (vec![Shapes, Text, Files], Some(Shapes)),
        (vec![Png, Text, Files], Some(FirstFile)),
        (vec![Files], Some(FirstFile)),
        (vec![Png, Text], Some(Text)),
        (vec![Png], None),
        (vec![], None),
    ] {
        assert_eq!(first_source(&held), read, "{held:?}");
    }
}
