use diacraft_container::xml::parse;

use super::lacks_declaration;

/// Whether the part lacks the declaration.
fn lacks(part: &str) -> bool {
    lacks_declaration(&parse(part.as_bytes()).unwrap())
}

#[test]
fn a_name_under_our_prefix_needs_a_declaration_on_its_element_or_round_it() {
    let ours = r#"xmlns:diacraft="urn:app.diacraft:extension""#;
    let elsewhere = r#"xmlns:diacraft="urn:example:other""#;
    for (part, expected) in [
        ("<a/>".to_owned(), false),
        ("<a><b x='1'>diacraft:id</b><!-- diacraft:id --></a>".to_owned(), false),
        ("<a><b diacraft:id='1'/></a>".to_owned(), true),
        ("<a><b><c/><diacraft:d/></b></a>".to_owned(), true),
        ("<a diacraft:id='1'/>".to_owned(), true),
        ("<diacraft:a/>".to_owned(), true),
        // Declared on the element itself, after the name that uses it, and round it.
        (format!("<a><b diacraft:id='1' {ours}/></a>"), false),
        (format!("<a><b {ours}><c><diacraft:d diacraft:e='1'/></c></b></a>"), false),
        (format!("<a {ours}><b diacraft:id='1'/></a>"), false),
        // The declaration of an element is in force in it and nowhere after it.
        (format!("<a><b {ours}/><c diacraft:id='1'/></a>"), true),
        (format!("<a><b><c {ours}/></b><c diacraft:id='1'/></a>"), true),
        // Bound to another namespace it is bound.
        (format!("<a {elsewhere}><b diacraft:id='1'/></a>"), false),
        (format!("<a><b {elsewhere} diacraft:id='1'/><c diacraft:id='1'/></a>"), true),
        // Other names.
        ("<a><b diacraft='1' Diacraft:id='1' diacraft1:id='1' xdiacraft:id='1' diacraf:id='1'/></a>".to_owned(), false),
    ] {
        assert_eq!(lacks(&part), expected, "{part}");
    }
}

/// The walk goes as deep as a tree does (200 levels), with no recursion, and comes back up.
#[test]
fn the_walk_comes_back_from_the_deepest_element() {
    let deep = |inside: &str, after: &str| format!("{}{inside}{}{after}</a>", "<a>".repeat(199), "</a>".repeat(198));
    assert!(lacks(&deep("<diacraft:b/>", "")));
    assert!(lacks(&deep("", "<b diacraft:id='1'/>")));
    assert!(!lacks(&deep("", "<b id='1'/>")));
}
