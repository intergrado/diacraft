use super::*;

/// What the flows allow: a word that is wrong for them is changed, and no other.
#[test]
fn a_kept_direction_follows_the_flows() {
    for (kept, incoming, outgoing, written) in [
        ("Converging", 2, 1, Some("Converging")),
        ("Converging", 2, 2, Some("Mixed")),
        ("Converging", 1, 2, Some("Diverging")),
        ("Converging", 1, 1, Some("Converging")),
        ("Diverging", 1, 2, Some("Diverging")),
        ("Diverging", 2, 1, Some("Converging")),
        ("Diverging", 3, 3, Some("Mixed")),
        ("Mixed", 2, 2, Some("Mixed")),
        ("Mixed", 2, 1, Some("Converging")),
        ("Mixed", 1, 2, Some("Diverging")),
        ("Mixed", 1, 1, None),
        ("Mixed", 0, 0, None),
        ("Unspecified", 2, 2, None),
        ("mixed", 2, 2, None),
        ("", 2, 1, None),
    ] {
        assert_eq!(direction(kept, incoming, outgoing), written, "{kept} with {incoming} in and {outgoing} out");
    }
}

#[test]
fn a_direction_is_never_one_that_the_flows_forbid() {
    for kept in ["Converging", "Diverging", "Mixed", "Unspecified"] {
        for incoming in 0..4 {
            for outgoing in 0..4 {
                match direction(kept, incoming, outgoing) {
                    Some("Converging") => assert!(outgoing < 2),
                    Some("Diverging") => assert!(incoming < 2),
                    Some("Mixed") => assert!(incoming > 1 && outgoing > 1),
                    Some(other) => panic!("{other} is no direction"),
                    None => assert!(kept == "Unspecified" || kept == "Mixed" && incoming < 2 && outgoing < 2),
                }
            }
        }
    }
}
