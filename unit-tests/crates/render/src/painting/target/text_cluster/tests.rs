use super::*;

/// Glyphs an inch wide at `xs`, for the characters `chars`; the first draws `drawn`.
fn glyphs(xs: &[f64], chars: Range<usize>, drawn: Drawn) -> Vec<PlacedGlyph> {
    let glyph = |x: &f64| PlacedGlyph { gid: 1, x: *x, y: 0.0, advance: 1.0, chars: chars.clone(), drawn: Drawn::Rest, rtl: false };
    let mut glyphs: Vec<PlacedGlyph> = xs.iter().map(glyph).collect();
    glyphs[0].drawn = drawn;
    glyphs
}

fn together(letters: &str) -> Drawn {
    Drawn::Cluster(letters.into())
}

#[test]
fn each_letter_of_a_cluster_has_a_place() {
    let places = |xs: &[f64], drawn: Drawn, count: usize| {
        let glyphs = glyphs(xs, 0..1, drawn);
        let cluster = TextCluster::new(&glyphs);
        assert_eq!(cluster.letters().count(), count);
        cluster.letter_places(count).collect::<Vec<f64>>()
    };
    assert_eq!(places(&[3.0], Drawn::Letter('a'), 1), [3.0]);
    assert_eq!(places(&[3.0, 3.25], together("\u{11C}"), 1), [3.0], "a built letter stands at its base");
    assert_eq!(places(&[3.0, 3.25], together("G\u{302}"), 2), [3.0, 3.25], "each character at its own glyph");
    assert_eq!(places(&[3.0], together("fi"), 2), [3.0, 3.5], "the letters of a ligature share its width");
}

#[test]
fn a_cluster_says_what_it_is_to_a_writer() {
    let one = glyphs(&[0.0], 0..1, Drawn::Letter('a'));
    let built = glyphs(&[0.0, 0.0], 0..1, together("\u{11C}"));
    let thai = glyphs(&[0.0, 0.0], 0..2, together("\u{E01}\u{E34}"));
    let space = glyphs(&[0.0], 0..1, Drawn::Letter(' '));
    let mut missing = glyphs(&[0.0, 0.0], 0..1, together("\u{11C}"));
    missing[1].gid = 0;
    let of = TextCluster::new;
    assert!(of(&one).is_one_letter() && !of(&built).is_one_letter() && !of(&thai).is_one_letter());
    assert!(!of(&one).is_joined() && !of(&built).is_joined() && of(&thai).is_joined());
    assert!(of(&space).is_blank() && !of(&built).is_blank());
    assert!(of(&built).is_drawn() && !of(&missing).is_drawn());
}

#[test]
fn a_cluster_follows_one_before_it_in_the_text_or_of_the_same_letter() {
    let at = |chars: Range<usize>| glyphs(&[0.0], chars, Drawn::Letter('S'));
    let (first, second, third) = (at(0..1), at(1..2), at(1..2));
    let of = TextCluster::new;
    assert!(of(&second).follows(&of(&first)));
    assert!(!of(&first).follows(&of(&second)));
    assert!(of(&third).follows(&of(&second)), "the second S of a ß in capitals");
}
