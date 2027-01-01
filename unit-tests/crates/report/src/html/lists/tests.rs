use super::*;

/// What `steps` write: each item's text after it, then every list closed.
fn written(steps: &[(u8, Option<u32>, &str)]) -> String {
    let mut text = String::new();
    let mut out = Out::new(&mut text, usize::MAX);
    let mut lists = Lists::default();
    for &(level, number, content) in steps {
        lists.item(&mut out, level, number).unwrap();
        out.push(content).unwrap();
    }
    lists.close(&mut out).unwrap();
    text
}

#[test]
fn bullets_and_numbers_nest_by_level() {
    let text = written(&[(0, None, "a"), (1, None, "b"), (1, Some(1), "c"), (0, None, "d")]);
    assert_eq!(text, "<ul>\n<li>a\n<ul>\n<li>b</li>\n</ul>\n<ol>\n<li>c</li>\n</ol>\n</li>\n<li>d</li>\n</ul>\n");
}

#[test]
fn a_first_item_at_level_2_stands_two_lists_deep() {
    let text = written(&[(2, None, "e")]);
    let wrapper = "<ul>\n<li style=\"list-style-type:none\">\n";
    assert_eq!(text, format!("{wrapper}{wrapper}<ul>\n<li>e</li>\n</ul>\n</li>\n</ul>\n</li>\n</ul>\n"));
}

#[test]
fn a_level_skipped_below_an_item_stands_one_list_deeper_than_that() {
    let text = written(&[(0, None, "a"), (2, Some(1), "c"), (1, None, "b")]);
    assert_eq!(text, "<ul>\n<li>a\n<ul>\n<li style=\"list-style-type:none\">\n<ol>\n<li>c</li>\n</ol>\n</li>\n<li>b</li>\n</ul>\n</li>\n</ul>\n");
}

#[test]
fn a_numbered_list_starts_where_it_starts_and_keeps_its_numbers() {
    let text = written(&[(0, Some(3), "c"), (0, Some(4), "d"), (0, Some(9), "e"), (0, Some(10), "f")]);
    assert_eq!(text, "<ol start=\"3\">\n<li>c</li>\n<li>d</li>\n<li value=\"9\">e</li>\n<li>f</li>\n</ol>\n");
}

#[test]
fn a_bullet_after_a_number_at_one_level_is_a_new_list() {
    let text = written(&[(0, Some(1), "a"), (0, None, "b"), (0, Some(0), "c")]);
    assert_eq!(text, "<ol>\n<li>a</li>\n</ol>\n<ul>\n<li>b</li>\n</ul>\n<ol start=\"0\">\n<li>c</li>\n</ol>\n");
}

#[test]
fn the_last_number_does_not_overflow() {
    let text = written(&[(0, Some(u32::MAX), "a"), (0, Some(u32::MAX), "b")]);
    assert_eq!(text, "<ol start=\"4294967295\">\n<li>a</li>\n<li>b</li>\n</ol>\n");
}
