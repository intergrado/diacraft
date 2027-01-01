use super::*;

/// The weight of what `walk` walks.
fn of(walk: impl FnOnce(&mut Weight)) -> u64 {
    let mut weight = Weight::default();
    walk(&mut weight);
    weight.bytes
}

/// A list of one attribute, whose name has five letters and its value three.
fn attrs() -> RawAttrs {
    RawAttrs::from_pairs([("svg:x", "1cm")])
}

/// What such a list holds: the list behind its counts, its places, and the two texts behind theirs.
fn of_the_list(attrs: &RawAttrs) -> u64 {
    let places = attrs.shared_list().unwrap().capacity();
    allocation(COUNTS + 24) + allocation(places * 32) + allocation(COUNTS + 5) + allocation(COUNTS + 3)
}

/// An allocation is weighed above its size by an eighth and by what the allocator keeps.
#[test]
fn an_allocation_weighs_more_than_its_size() {
    assert_eq!((allocation(0), allocation(80), allocation(73)), (24, 80 + 10 + 24, 80 + 10 + 24));
    assert!(allocation(usize::MAX) >= usize::MAX as u64);
}

/// A map has a power of two of places, of which an eighth stays free but in the smallest.
#[test]
fn a_map_is_weighed_by_its_places() {
    let places = |capacity: usize| (table(capacity, 7) - 32) / 8;
    let grown = |count: usize| (0..count).map(|at| (at, at)).collect::<HashMap<_, _>>().capacity();
    assert_eq!([1, 3, 7, 14, 28, 56, 448, 57_344].map(places), [4, 4, 8, 16, 32, 64, 512, 65_536]);
    for count in [1, 3, 4, 7, 8, 14, 15, 28, 29, 1_000, 57_345] {
        assert!(places(grown(count)).is_power_of_two() && places(grown(count)) > count, "{count}");
    }
    assert_eq!(table(usize::MAX, 8), usize::MAX);
}

/// Objects that share a list hold it once, and those that say the same in lists of their own hold each.
#[test]
fn a_list_that_two_objects_share_is_weighed_once() {
    let (shared, own) = (attrs(), attrs());
    let copy = shared.clone();
    let one = of_the_list(&shared);
    assert_eq!(of(|weight| weight.raw(&own)), one);
    assert_eq!(of(|weight| [&shared, &copy].into_iter().for_each(|attrs| weight.raw(attrs))), one);
    assert_eq!(of(|weight| [&shared, &own].into_iter().for_each(|attrs| weight.raw(attrs))), 2 * one);
    assert_eq!(of(|weight| weight.raw(&RawAttrs::new())), 0);
}

/// A slot that two shapes share is weighed once, with all that it holds: the held values with the places of their list, and an empty slot is nothing.
#[test]
fn a_slot_is_weighed_once_with_what_it_holds() {
    let mut slot: Ext<OdfShape> = Ext::default();
    let units = attrs();
    let list = of_the_list(&units);
    slot.make_mut().odf.units = units;
    slot.make_mut().native.raw = attrs();
    let copy = slot.clone();
    let one = allocation(COUNTS + size_of::<ExtData<OdfShape>>()) + 2 * list;
    assert_eq!(of(|weight| weight.slot(&slot, |weight, odf| weight.odf_shape(odf))), one);
    assert_eq!(of(|weight| [&slot, &copy].into_iter().for_each(|slot| weight.slot(slot, |weight, odf| weight.odf_shape(odf)))), one);
    assert_eq!(of(|weight| weight.slot(&Ext::<OdfShape>::default(), |weight, odf| weight.odf_shape(odf))), 0);
}

/// An element is weighed with its children, however many levels of them there are, and once where two paragraphs hold it.
#[test]
fn an_element_is_weighed_with_all_its_levels() {
    let element = |children: Vec<RawNode>| RawElement { name: Arc::from("a"), attrs: RawAttrs::new(), children };
    let mut nested = element(Vec::new());
    let name = allocation(COUNTS + 1);
    for _ in 0..200 {
        nested = element(vec![RawNode::Element(nested)]);
    }
    let whole = allocation(COUNTS + size_of::<RawElement>()) + 201 * name + 200 * allocation(size_of::<RawNode>());
    let shared = Arc::new(nested);
    let copy = Arc::clone(&shared);
    assert_eq!(of(|weight| [&shared, &copy].into_iter().for_each(|element| weight.element(element))), whole);
}

/// The parts of a text are weighed with the places of their list, a node in a box of its own, and a string that two parts hold once.
#[test]
fn the_parts_of_a_text_are_weighed_with_their_strings() {
    let (hello, mark) = (Arc::<str>::from("hello"), RawNode::Text(Arc::from("mark")));
    let parts = vec![TextPart::Chars(Arc::clone(&hello)), TextPart::Cp(1), TextPart::Hidden(Arc::clone(&hello)), TextPart::OdfRaw(Box::new(mark))];
    let wanted = allocation(4 * size_of::<TextPart>()) + allocation(COUNTS + 5) + allocation(size_of::<RawNode>()) + allocation(COUNTS + 4);
    assert_eq!(of(|weight| weight.parts(&parts)), wanted);
    assert_eq!(of(|weight| weight.parts(&Vec::new())), 0);
}
