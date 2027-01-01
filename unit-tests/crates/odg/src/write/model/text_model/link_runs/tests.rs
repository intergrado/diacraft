use diacraft_doc::RawAttrs;

use super::*;

fn link(from: u32, to: u32, name: &str) -> OdfRun {
    let attrs = RawAttrs::from_pairs([("xlink:href", name), ("xml:id", "id1")]);
    OdfRun { from, to, element: Some(Arc::new(RawElement { name: Arc::from("text:a"), attrs, children: Vec::new() })), ..OdfRun::default() }
}

/// A stretch is cut only where it lies over one end of a link: what is wholly inside a link or round one nests as it is.
#[test]
fn a_stretch_that_crosses_a_link_is_cut_at_it() {
    let cut = |stretches: &[(usize, usize, u32)], links: &[(usize, usize)]| cut_at_links(stretches.to_vec(), links);
    assert_eq!(cut(&[(0, 9, 1)], &[]), [(0, 9, 1)]);
    assert_eq!(cut(&[(0, 9, 1)], &[(2, 5)]), [(0, 9, 1)]);
    assert_eq!(cut(&[(0, 2, 1), (2, 4, 2), (4, 9, 1)], &[(2, 5)]), [(0, 2, 1), (2, 4, 2), (4, 5, 1), (5, 9, 1)]);
    assert_eq!(cut(&[(0, 4, 1), (4, 9, 2)], &[(2, 6)]), [(0, 2, 1), (2, 4, 1), (4, 6, 2), (6, 9, 2)]);
    assert_eq!(cut(&[(0, 4, 1), (4, 9, 2)], &[(0, 9)]), [(0, 4, 1), (4, 9, 2)]);
    assert_eq!(cut(&[(3, 9, 1), (9, 12, 2)], &[(1, 5), (7, 10)]), [(3, 5, 1), (5, 7, 1), (7, 9, 1), (9, 10, 2), (10, 12, 2)]);
}

/// The runs of a paragraph are the file's own while the links that stand in it are the file's own; other links go in the place of those, and the other runs stay.
#[test]
fn a_paragraph_has_the_links_that_stand_in_it() {
    let span = OdfRun { from: 0, to: 9, ..OdfRun::default() };
    let own = [span.clone(), link(2, 5, "a")];
    let runs = |standing: Option<Vec<OdfRun>>| LinkRuns { standing: standing.map(|links| HashMap::from([(3, links)])), lost: 0 };
    let of = |links: &LinkRuns, at: usize| {
        links.of_paragraph(at, &own, &mut WriteWork { step_cap: u64::MAX, ..WriteWork::default() }).unwrap().into_owned()
    };
    assert_eq!(of(&runs(None), 3), own);
    let same = runs(Some(vec![link(2, 5, "a")]));
    assert!(matches!(same.of_paragraph(3, &own, &mut WriteWork { step_cap: u64::MAX, ..WriteWork::default() }).unwrap(), Cow::Borrowed(_)));
    assert_eq!(of(&runs(Some(vec![link(0, 9, "b")])), 3), [link(0, 9, "b"), span.clone()]);
    assert_eq!(of(&same, 4), [span]);
}
