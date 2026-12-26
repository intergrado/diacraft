//! The law of the writer: every detail that the schema lets stand together goes into its place and comes back the same, and the file with it.

use diacraft_bpmn::schema::{self, Element, element};

use super::maker::{Maker, OF_PROCESS, declare, is_kept, is_kept_child, name_all, put_root};
use super::places::{Holder, Place, names_a_resource, places, put, whole};
use super::*;

pub const SEEDS: u64 = 20;

/// `el`, the details of one place, with what others name in it.
fn with_named(mut el: El, place: &Place<'_>) -> El {
    let more: &[&str] = match place.el.local() {
        "process" => &OF_PROCESS,
        "collaboration" => &[r#"<bpmn:correlationKey id="Key"/>"#],
        "resource" => &[r#"<bpmn:resourceParameter id="Param"/>"#],
        _ => return el,
    };
    let kind = element(place.el.local()).unwrap();
    // A process has one of these alone.
    el.children.retain(|child| !matches!(child, Child::El(el) if el.is("ioSpecification")));
    let mut added = El { name: "details".to_owned(), ..El::default() };
    added.children = more.iter().map(|text| Child::El(parse(text.as_bytes()).unwrap())).collect();
    declare(&mut added);
    el.children.extend(added.children);
    el.children.sort_by_key(|child| if let Child::El(el) = child { kind.child(el.local()).map(|(at, _)| at) } else { None });
    if place.holder == Holder::Resource {
        el.set_attr("id", "Clerk");
    }
    el
}

/// `el`, the details of one place, with the roles that say a name of a row before those that no row can say, as an activity has them.
fn rows_first(mut el: El, place: &Place<'_>) -> El {
    let kind = element(place.el.local()).unwrap();
    let is_activity = kind.attribute("isForCompensation").is_some();
    let order = |child: &Child| {
        let Child::El(child) = child else { return None };
        let is_role = ["humanPerformer", "performer", "potentialOwner", "resourceRole"].contains(&child.local());
        Some((kind.child(child.local()).map(|(at, _)| at), is_activity && is_role && !names_a_resource(child)))
    };
    el.children.sort_by_key(order);
    el
}

/// The details that the element `el` of a written file has, which stands in the file without any as `plain`: each by the table of the schema.
fn taken(plain: &El, el: &El) -> El {
    let kind = element(el.local()).unwrap();
    let mut found = El { name: "details".to_owned(), ..El::default() };
    for (name, value) in el.attrs.iter().filter(|(name, _)| !name.starts_with("xmlns")) {
        let is_plain_type = name == "xsi:type" && value == "bpmn:tExpression";
        let is_other_id = name == "id" && plain.attr("id") != Some(value.as_str());
        if is_plain_type || is_other_id || is_kept(plain, kind, name) {
            found.attrs.push((name.clone(), value.clone()));
        }
    }
    let children = el.elements().filter(|child| child.prefix() == "bpmn" && is_kept_child(plain, kind, child.local()));
    found.children = children.cloned().map(Child::El).collect();
    declare(&mut found);
    found
}

/// What `child`, which stands at `place`, is in the schema: the type that it says it is of, or that of its place. `None` for one that is only a value.
pub fn kind_of(child: &El, place: &schema::Child) -> Option<&'static Element> {
    let said = child.attr("xsi:type").and_then(|said| said.strip_prefix("bpmn:t"));
    let own = said.map(|said| element(&format!("{}{}", said[..1].to_ascii_lowercase(), &said[1..])).unwrap());
    own.or_else(|| place.element(child.local()))
}

/// Fails unless the children of `el`, which is `kind` in the schema, stand in the order of the schema and not more than it lets, and theirs too.
fn is_in_order(el: &El, kind: &'static Element) {
    let mut last = None;
    for child in el.elements().filter(|child| child.prefix() == "bpmn") {
        let places: Vec<_> = kind.children().collect();
        let at = places.iter().position(|place| place.names.contains(&child.local()));
        let at = at.unwrap_or_else(|| panic!("a {} in a {}", child.name, el.name));
        assert!(last < Some(at) || last == Some(at) && places[at].is_many, "{} in {} stands too late or too often", child.name, el.name);
        last = Some(at);
        if let Some(kind) = kind_of(child, places[at]) {
            is_in_order(child, kind);
        }
    }
    let missing = kind.children().find(|place| place.is_required && !el.elements().any(|child| place.names.contains(&child.local())));
    assert!(missing.is_none(), "{} lacks one of {:?}", el.name, missing.map(|place| place.names));
}

/// A file with every detail that the seed `seed` gives, and the details of each place.
pub fn made(plain: &El, file: &File, seed: u64) -> (File, Vec<(Holder, Part)>) {
    let mut maker = Maker::new(seed);
    let mut full = file.clone();
    full.roots = maker.roots();
    let detailed = places(plain, file).into_iter().map(|place| {
        let may_have_id = matches!(place.of, Of::Loop | Of::Definition { .. } | Of::Multiplicity | Of::State | Of::Condition | Of::Lanes);
        let made = several(rows_first(with_named(maker.details(place.el, may_have_id), &place), &place), &place);
        (place.holder, Part { details: Some(made), ..Part::new(place.of) })
    });
    let parts: Vec<(Holder, Part)> = detailed.collect();
    (put(&full, parts.clone()), parts)
}

/// `el`, whose number says that several take part where the drawing does. One that says something else is of a pool that got its mark later, and is not written.
fn several(mut el: El, place: &Place<'_>) -> El {
    if place.of == Of::Multiplicity && el.attr("maximum").is_some_and(|most| most.trim().parse::<f64>().is_ok_and(|most| most <= 1.0)) {
        el.set_attr("maximum", "3");
    }
    el
}

/// How many details `el` has.
fn count(el: &El) -> usize {
    el.attrs.iter().filter(|(name, _)| !name.starts_with("xmlns")).count() + el.elements().count()
}

#[test]
fn every_detail_stands_in_its_place_and_comes_back_and_the_file_with_it() {
    let file = whole();
    let plain = root(&file);
    let mut kinds: Vec<String> = Vec::new();
    for seed in 0..SEEDS {
        let (full, parts) = made(&plain, &file, seed);
        let (text, told) = kept(&full);
        assert!(told.left_out.is_empty(), "seed {seed}: {told:?}\n{text}");
        let expected: usize = parts.iter().filter_map(|(_, part)| part.details.as_ref()).map(count).sum();
        assert_eq!(told.written, u64::try_from(expected + full.roots.len()).unwrap(), "seed {seed}");
        let written = parse(text.as_bytes()).unwrap();
        is_in_order(&written, element("definitions").unwrap());

        // What a reader finds in it is what was put in.
        let (before, after) = (places(&plain, &file), places(&written, &file));
        assert_eq!(
            before.iter().map(|one| (one.holder, one.of)).collect::<Vec<_>>(),
            after.iter().map(|one| (one.holder, one.of)).collect::<Vec<_>>()
        );
        let mut again = Vec::new();
        for ((before, after), (holder, part)) in before.iter().zip(&after).zip(&parts) {
            let found = Part { details: Some(taken(before.el, after.el)), ..Part::new(after.of) };
            assert!(
                same(&entry(vec![part.clone()], &[]), &entry(vec![found.clone()], &[])),
                "seed {seed}, {}:\n{part:#?}\n{found:#?}",
                after.el.name
            );
            kinds.push(after.el.name.clone());
            again.push((*holder, found));
        }
        let mut roots = Vec::new();
        for el in written.elements().filter(|el| el.attr("id").is_some_and(|id| id.starts_with("Root_"))) {
            let mut read = of_document("<bpmn:message/>", &[]);
            put_root(&mut read, el.clone());
            let id = el.attr("id").unwrap();
            let is_it = |root: &&Root| root.settings.parts[0].details.as_ref().unwrap().elements().next().unwrap().attr("id") == Some(id);
            let put_in = full.roots.iter().find(is_it).unwrap();
            assert!(same(&entry(put_in.settings.parts.clone(), &[]), &entry(read.settings.parts.clone(), &[])), "seed {seed}: {id}");
            roots.push(read);
        }
        name_all(&mut roots);
        let second = put(&File { roots, ..file.clone() }, again);
        let (second, told_again) = kept(&second);
        assert!(text == second, "seed {seed}:\n{text}\n{second}");
        assert_eq!(told, told_again);
    }
    kinds.sort_unstable();
    kinds.dedup();
    assert!(kinds.len() >= 50, "{} kinds of elements had details: {kinds:?}", kinds.len());
}

#[test]
fn the_file_with_its_details_taken_out_is_the_one_without() {
    let file = whole();
    let plain = root(&file);
    let (full, _) = made(&plain, &file, 7);
    let mut written = parse(kept(&full).0.as_bytes()).unwrap();
    assert_ne!(names(&written), names(&plain));
    without(&mut written, &plain);
    assert_eq!(names(&written), names(&plain));
}

/// Takes out of `el` what `plain`, the same element of the file without details, has not, and gives it back what the file says better.
fn without(el: &mut El, plain: &El) {
    let kind = element(el.local());
    let is_own =
        |child: &El| kind.is_none_or(|kind| !is_kept_child(plain, kind, child.local()) || plain.elements().any(|own| own.name == child.name));
    let is_root = |child: &El| child.attr("id").is_some_and(|id| id.starts_with("Root_"));
    el.children.retain(|child| !matches!(child, Child::El(child) if is_root(child) || !is_own(child)));
    let mut own = plain.elements();
    for child in &mut el.children {
        let Child::El(child) = child else { continue };
        let own = own.next().unwrap_or_else(|| panic!("a {} too many", child.name));
        assert_eq!(child.name, own.name);
        if own.is("condition") {
            child.clone_from(own);
        }
        without(child, own);
    }
    assert!(own.next().is_none(), "{} lacks a child", el.name);
    // The writer's own attributes keep their order.
    let kept: Vec<&str> = el.attrs.iter().map(|(name, _)| name.as_str()).filter(|name| plain.attr(name).is_some()).collect();
    let is_moved = |name: &str| ["isExecutable", "maximum", "name"].contains(&name);
    let order = |names: Vec<&str>| names.into_iter().filter(|name| !is_moved(name)).map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(order(kept), order(plain.attrs.iter().map(|(name, _)| name.as_str()).collect()), "{}", el.name);
    el.attrs.clone_from(&plain.attrs);
}

/// The names, the attributes and the texts of `el` in words, without the blanks between its elements.
fn names(el: &El) -> String {
    let children: String = el.elements().map(names).collect();
    let text = if children.is_empty() { el.text() } else { String::new() };
    format!("<{} {:?}>{}{children}</>\n", el.name, el.attrs, text.trim())
}
