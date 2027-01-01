use super::*;

fn link(name: (usize, usize), at: (usize, usize, usize)) -> TextLink {
    let element = RawElement { name: Arc::from("text:a"), attrs: RawAttrs::from_pairs([("xlink:href", "u")]), children: Vec::new() };
    let (paragraph, from, to) = at;
    TextLink { paragraph: name.0, run: name.1, at: LinkPlace { paragraph, from, to }, element: Arc::new(element), held: Vec::new() }
}

/// A link has its two tags in its paragraph, after the marks of the file, and no two links share a number.
#[test]
fn each_link_that_came_back_has_two_tags_in_its_paragraph() {
    let links = [link((0, 0), (0, 4, 8)), link((0, 1), (0, 8, 9)), link((2, 0), (3, 0, 5))];
    let back = CameBack::of(&links, |link| link.paragraph != 1);
    assert_eq!((back.any(), back.len()), (true, 3));
    assert_eq!([0, 1, 3].map(|paragraph| back.stand_in(paragraph)), [true, false, true]);
    let tags = back.tags_in(0).unwrap();
    let ends: Vec<(usize, bool)> = tags.iter().map(|tag| (tag.at, tag.link.unwrap().closes)).collect();
    assert_eq!(ends, [(4, false), (8, true), (8, false), (9, true)]);
    assert!(tags.iter().all(|tag| tag.back.is_some() && tag.bytes == (0, 0) && tag.seq > 1_000_000));
    assert!(tags[0].link.unwrap().link == tags[1].link.unwrap().link && tags[1].link.unwrap().link != tags[2].link.unwrap().link);
    assert_eq!(back.tags_in(1).unwrap(), []);
    let mut landed = Vec::new();
    back.land(|paragraph| paragraph == 3, &mut landed).unwrap();
    assert_eq!(landed.iter().map(|landed| (landed.target, landed.zero.at)).collect::<Vec<_>>(), [(Target::New(3), 0), (Target::New(3), 5)]);
}

/// Of the parts of a link that is divided only the first is the one that has its name; a link that the file has is none that came back.
#[test]
fn the_parts_of_a_divided_link_stand_one_after_the_other() {
    let links = [link((0, 0), (0, 4, 8)), link((0, 0), (1, 0, 3)), link((1, 0), (2, 0, 3))];
    let back = CameBack::of(&links, |link| link.paragraph == 0);
    let again = |paragraph: usize| back.tags_in(paragraph).unwrap().iter().map(|tag| tag.link.unwrap().again).collect::<Vec<_>>();
    assert_eq!((again(0), again(1), again(2)), (vec![false; 2], vec![true; 2], vec![]));
    assert!(!CameBack::of(&links, |_| false).any());
}
