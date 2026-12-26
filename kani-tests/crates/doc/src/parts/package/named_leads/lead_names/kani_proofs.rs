//! Kani proofs of which leads the `Id`s of shapes name ([`lists_of`], [`is_named`]): an `Id` counts in its own part, and what a shape may lead to stays.
//!
//! The question is always of one lead, a part and an `Id`, and an `Id` that is another text names nothing of it, so the proofs have **shapes that all hold the `Id` of the lead**, on pages whose parts
//! are any of 256. Three shapes: one that names the lead, one that does not, and one beside them. The lists are kept as their answers for the one lead: what a set was given it holds.
//!
//! **Not proved here:** the walk of the shapes, which says which `Id`s they hold (`look`), and the sets themselves.

use super::{Care, Lists, is_named, lists_of};

/// How many shapes hold the `Id`.
const SHAPES: usize = 3;

/// A shape that holds the `Id` of the lead: the part of its page or master, and the part it says its `Id`s are of. Parts are numbers here.
#[derive(Clone, Copy)]
struct Holder {
    part: Option<u8>,
    says: Option<u8>,
}

fn any_holder() -> Holder {
    let any = || if kani::any() { Some(kani::any()) } else { None };
    Holder { part: any(), says: any() }
}

/// The lists for the lead of the part `source` after the walk of the shapes `among`.
fn held(care: Care, source: u8, among: &[Holder; SHAPES]) -> Lists {
    let mut held = Lists { own: false, said: false, anywhere: false };
    let mut at = 0;
    while at < SHAPES {
        let Holder { part, says } = among[at];
        let lists = lists_of(care, part.is_some(), says.map(|says| part == Some(says)));
        held.own |= lists.own & (part == Some(source));
        held.said |= lists.said & (says == Some(source));
        held.anywhere |= lists.anywhere;
        at += 1;
    }
    held
}

/// **Never a lead too few:** a lead that a shape may lead to is named. A shape may lead to the row of its page's part, on a page with no part to the row of the part it says, and there to every
/// row with the `Id` when it says none. One that stands on a page with a part and says another may lead to either.
#[kani::proof]
#[kani::unwind(4)]
fn a_lead_that_a_shape_may_lead_to_is_named() {
    let source: u8 = kani::any();
    let among = [any_holder(), any_holder(), any_holder()];
    let named = is_named(held(Care::MayBe, source, &among));
    let mut at = 0;
    while at < SHAPES {
        let Holder { part, says } = among[at];
        let (of_its_page, it_says_so, in_doubt) = (part == Some(source), says == Some(source), part.is_none() && says.is_none());
        if of_its_page || it_says_so || in_doubt {
            assert!(named);
        }
        at += 1;
    }
    let [first, second, _] = among;
    kani::cover!(named & (first.part.is_none()) & (first.says == Some(source)) & (second.part == Some(source)), "the copy of a page beside the page");
    kani::cover!(
        first.part.is_some() & (first.part != Some(source)) & (first.says == Some(source)),
        "a shape of one page that says the part of another"
    );
}

/// **No lead too many:** one that is named is named by a shape of its own part's page, by one that says its part, or by one on a page with no part that says none, which is the only doubt. So the same
/// `Id` on a page with another part keeps nothing.
#[kani::proof]
#[kani::unwind(4)]
fn a_lead_is_not_named_because_a_page_of_another_part_uses_the_same_id() {
    let source: u8 = kani::any();
    let among = [any_holder(), any_holder(), any_holder()];
    let named = is_named(held(Care::MayBe, source, &among));
    let mut may_lead = false;
    let mut at = 0;
    while at < SHAPES {
        let Holder { part, says } = among[at];
        may_lead |= match part {
            Some(part) => part == source || says == Some(source),
            None => says.is_none() || says == Some(source),
        };
        at += 1;
    }
    assert!(named == may_lead);
    let elsewhere = |holder: Holder| holder.part.is_some() & (holder.part != Some(source)) & holder.says.is_none();
    kani::cover!(!named & elsewhere(among[0]) & elsewhere(among[1]) & elsewhere(among[2]), "the `Id` on pages of other parts alone");
    kani::cover!(!named & among[0].part.is_none() & (among[0].says != Some(source)), "the copy of a page of another part");
}

/// **The note takes sure names** (`Care::Named`): an `Id` goes into one list, that of its page's part where there is one, whatever else the shape says. So the note never says of another part's lead
/// that a shape named it, and a save never takes that for one a person deleted.
#[kani::proof]
fn a_sure_name_is_of_the_part_of_its_page_alone() {
    let Holder { part, says } = any_holder();
    let lists = lists_of(Care::Named, part.is_some(), says.map(|says| part == Some(says)));
    assert!(u8::from(lists.own) + u8::from(lists.said) + u8::from(lists.anywhere) == 1);
    assert!(lists.own == part.is_some());
    assert!(lists.said == (part.is_none() && says.is_some()));
    kani::cover!(lists.own & says.is_some() & (says != part), "a shape of a page that says another part");
    kani::cover!(lists.anywhere, "a shape of a page with no part that says none");
}
