use super::*;
use crate::ext::as_master::AsMaster;
use crate::ext::fingerprint::Fp;

fn tier2(linked: bool) -> Tier2 {
    let item = AsMaster { stamp: Fp(1), size: (1.0, 1.0), sections: Vec::new() };
    let mut t = Tier2 { master_shape: linked.then_some(6), as_master: Some(item), ..Tier2::default() };
    t.fps.insert(Key::AsMaster.attr(), Fp(2).text());
    t
}

/// The link's key says both, once.
#[test]
fn a_stale_item_goes_with_the_link_under_one_key() {
    for mut stale in [vec![Key::AsMaster], vec![Key::Text, Key::AsMaster, Key::Master]] {
        let others = stale.iter().filter(|k| **k == Key::Text).count();
        let mut t = tier2(true);
        join_link(&t, &mut stale);
        assert_eq!(stale.iter().filter(|k| **k == Key::Master).count(), 1);
        assert_eq!(stale.len(), others + 1);
        take_out(&mut t, &stale);
        assert_eq!(t, Tier2::default());
    }
}

#[test]
fn an_item_with_no_link_goes_by_its_own_key_and_leaves_what_is_not_named() {
    let mut stale = vec![Key::AsMaster];
    let mut t = tier2(false);
    join_link(&t, &mut stale);
    assert_eq!(stale, [Key::AsMaster]);
    take_out(&mut t, &[Key::Text]);
    assert_eq!(t, tier2(false));
    take_out(&mut t, &stale);
    assert_eq!(t, Tier2::default());
    // The item alone goes when the master it names is another, and the link stays.
    let mut t = tier2(true);
    take_out(&mut t, &[Key::AsMaster]);
    assert_eq!(t, Tier2 { master_shape: Some(6), ..Tier2::default() });
}
