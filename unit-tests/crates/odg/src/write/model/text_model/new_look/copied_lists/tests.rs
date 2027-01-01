use super::*;

/// An element with those attributes and children.
fn el(name: &str, attrs: &[(&str, &str)], children: Vec<RawElement>) -> RawElement {
    let mut held = RawAttrs::new();
    for (name, value) in attrs {
        held.push(name, value);
    }
    RawElement { name: Arc::from(name), attrs: held, children: children.into_iter().map(RawNode::Element).collect() }
}

fn attrs(el: &RawElement) -> Vec<(&str, &str)> {
    el.attrs.iter().collect()
}

#[test]
fn a_copied_list_keeps_its_style_and_its_start_and_no_name_of_an_element() {
    let list = el("text:list", &[("xml:id", "list1"), ("text:style-name", "L1")], Vec::new());
    let unnamed = |el: &RawElement| unnamed(el, &HashSet::new(), &mut 0);
    assert_eq!(attrs(&unnamed(&list)), [("text:style-name", "L1")]);
    let item = el("text:list-item", &[("text:start-value", "4"), ("text:id", "i")], vec![el("text:number", &[("xml:id", "n")], Vec::new())]);
    let copied = unnamed(&item);
    assert_eq!(attrs(&copied), [("text:start-value", "4")]);
    assert!(elements(&copied).all(|number| attrs(number).is_empty()) && elements(&copied).count() == 1);
}

#[test]
fn a_list_that_goes_on_with_a_list_of_its_text_goes_on_with_the_numbers_before_it_and_no_other_does() {
    let list = el("t:list", &[("t:continue-list", "list1"), ("t:continue-numbering", "false"), ("t:style-name", "L1")], Vec::new());
    let mut elsewhere = 0;
    assert_eq!(attrs(&unnamed(&list, &HashSet::from(["list1"]), &mut elsewhere)), [("t:continue-numbering", "true"), ("t:style-name", "L1")]);
    assert_eq!(elsewhere, 0);
    assert_eq!(attrs(&unnamed(&list, &HashSet::from(["list2"]), &mut elsewhere)), [("t:style-name", "L1")]);
    assert_eq!(elsewhere, 1);
    let goes_on = el("t:list", &[("t:continue-numbering", "true")], Vec::new());
    assert_eq!(attrs(&unnamed(&goes_on, &HashSet::new(), &mut elsewhere)), [("t:continue-numbering", "true")]);
    assert_eq!(elsewhere, 1);
}

#[test]
fn what_a_level_says_beside_its_mark_its_font_and_its_indents_is_in_no_row() {
    let properties = el("style:list-level-properties", &[("text:min-label-width", "0.6cm"), ("fo:text-align", "end")], Vec::new());
    let look = el("style:text-properties", &[("fo:color", "#00aa00"), ("fo:font-size", "45%")], Vec::new());
    let bullet =
        el("text:list-level-style-bullet", &[("text:level", "2"), ("text:style-name", "T9"), ("text:bullet-char", "●")], vec![properties, look]);
    assert_eq!(unsaid_by_rows(&bullet), 3, "the style of the mark, its color and how it stands");
    assert_eq!(level_number(&bullet), 2);
    let number = el("text:list-level-style-number", &[("style:num-format", "1")], Vec::new());
    assert_eq!((unsaid_by_rows(&number), level_number(&number)), (1, 1));
}
