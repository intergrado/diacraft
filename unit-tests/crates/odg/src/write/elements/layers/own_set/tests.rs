use super::*;

fn layer(name: &str, more: &[(&str, &str)]) -> RawNode {
    let attrs = RawAttrs::from_pairs([(NAME, name)].into_iter().chain(more.iter().copied()));
    RawNode::Element(RawElement { name: Arc::from("draw:layer"), attrs, children: Vec::new() })
}

/// A page that was read with the layer set `set` of its own and whose rows are `rows` now.
fn page(set: Vec<RawNode>, rows: &[(&str, bool, bool, bool)]) -> Page {
    let mut page = Page::new(0, "Page");
    let element = RawElement { name: Arc::from("draw:layer-set"), attrs: RawAttrs::new(), children: set };
    let kept = &mut page.ext.make_mut().odf.kept;
    kept.raw.push("draw:master-page-name", "Default");
    kept.kept.push(0, RawNode::Element(element));
    let mut section = Section::new("Layer", None);
    for (at, (name, visible, print, locked)) in rows.iter().enumerate() {
        section.rows.push(Arc::new(layer_row(u32::try_from(at).unwrap(), name, *visible, *print, *locked)));
    }
    if !rows.is_empty() {
        Arc::make_mut(&mut page.sheet).sections.push(Arc::new(section));
    }
    page
}

/// The layers of the set that `page` is written with: each name with what its attributes say beside it.
fn written(page: &Page) -> Vec<(String, Vec<(String, String)>)> {
    let mut work = WriteWork { memory_room: u64::MAX, memory_cap: u64::MAX, ..WriteWork::default() };
    let set = OwnSet::of(page, &mut work).unwrap().unwrap();
    let elements = set.element.children.iter().filter_map(|node| match node {
        RawNode::Element(el) => Some(el),
        _ => None,
    });
    elements
        .map(|el| {
            let says = el.attrs.iter().filter(|(name, _)| *name != NAME).map(|(name, value)| (name.to_owned(), value.to_owned()));
            (el.attrs.get(NAME).unwrap_or_default().to_owned(), says.collect())
        })
        .collect()
}

fn says(name: &str, attrs: &[(&str, &str)]) -> (String, Vec<(String, String)>) {
    (name.to_owned(), attrs.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect())
}

#[test]
fn a_set_that_the_page_has_not_changed_is_written_as_it_was_read() {
    let set = vec![layer("layout", &[]), layer("Notes", &[(DISPLAY, "screen"), ("loext:x", "1")]), layer("Pipes", &[(PROTECTED, "true")])];
    let page = page(set.clone(), &[("Notes", true, false, false), ("Pipes", true, true, true)]);
    let mut work = WriteWork { memory_room: u64::MAX, memory_cap: u64::MAX, ..WriteWork::default() };
    let own = OwnSet::of(&page, &mut work).unwrap().unwrap();
    assert_eq!(own.element.children, set);
    assert_eq!(own.rows.unwrap().rows.len(), 2, "a layer that programs make of their own is no row");
}

#[test]
fn a_layer_that_the_page_lost_goes_one_that_it_gained_comes_last_and_a_changed_flag_is_said() {
    let set = vec![layer("layout", &[]), layer("Notes", &[(DISPLAY, "screen")]), layer("Pipes", &[(PROTECTED, "true"), ("loext:x", "1")])];
    let page = page(set, &[("New", false, false, false), ("Pipes", true, false, false)]);
    let expected = [says("layout", &[]), says("Pipes", &[("loext:x", "1"), (DISPLAY, "screen")]), says("New", &[(DISPLAY, "none")])];
    assert_eq!(written(&page), expected);
}

#[test]
fn two_layers_of_one_name_are_told_apart_by_their_order() {
    let set = vec![layer("Notes", &[(DISPLAY, "none")]), layer("Notes", &[])];
    let page = page(set, &[("Notes", false, false, false), ("Notes", true, true, false), ("Notes", true, true, true)]);
    assert_eq!(written(&page), [says("Notes", &[(DISPLAY, "none")]), says("Notes", &[]), says("Notes", &[(PROTECTED, "true")])]);
}

#[test]
fn a_page_with_no_set_of_its_own_has_none() {
    let mut work = WriteWork::default();
    assert!(OwnSet::of(&Page::new(0, "Page"), &mut work).unwrap().is_none());
    assert!(!has_own_set(&Page::new(0, "Page")) && has_own_set(&page(Vec::new(), &[])));
}
