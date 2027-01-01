//! The keyed children of an element ([`Rules::keyed`](crate::canon::Rules::keyed)): set apart from the others, given their place as written where it is content, and sorted by their key.

use super::{Builder, Canon, Item, KeyedEl, QUIET, Val, fold_key};

impl<'a> Builder<'_, 'a, '_> {
    /// A built child goes to its keyed set when a rule names it, else to the items in order.
    pub(super) fn place(&self, c: Canon<'a>, items: &mut Vec<Item<'a>>, keyed: &mut Vec<KeyedEl<'a>>) {
        // An element of a namespace that counts as nothing when extra is set apart, after the keyed ones.
        if self.rules.ignored_when_extra.contains(&c.name.ns) {
            keyed.push(KeyedEl { class: QUIET, key: Vec::new(), key_bytes: 0, place: None, el: c });
            return;
        }
        let class = self.rules.keyed.iter().position(|k| c.name.is(&k.child));
        match class.and_then(|class| self.rules.keyed.get(class).map(|rule| (class, rule))) {
            Some((class, rule)) => {
                let key: Vec<Option<Val<'a>>> =
                    rule.key.iter().map(|n| c.attrs.iter().find(|a| a.name.is(n)).map(|a| fold_key(&a.val, rule.fold))).collect();
                let key_bytes = key.iter().flatten().map(Val::len).sum();
                keyed.push(KeyedEl { class, key, key_bytes, place: None, el: c });
            }
            None => items.push(Item::El(Box::new(c))),
        }
    }

    /// Gives each child whose order is compared ([`Keyed::ordered`](crate::canon::Keyed::ordered)) its place among them, as written, and then sorts all the keyed children by class
    /// and key, those of one key in the order written.
    pub(super) fn sort_keyed(&mut self, keyed: &mut [KeyedEl<'a>]) {
        let mut next = 0u32;
        for k in keyed.iter_mut() {
            if self.rules.keyed.get(k.class).is_some_and(|rule| rule.ordered) {
                k.place = Some(next);
                next = next.saturating_add(1);
            }
        }
        let mut work = (0u64, 0u64);
        keyed.sort_by(|x: &KeyedEl<'a>, y: &KeyedEl<'a>| {
            work.0 += 1;
            work.1 += x.key_bytes.min(y.key_bytes) as u64;
            x.class.cmp(&y.class).then_with(|| x.key.cmp(&y.key))
        });
        self.work.canon_steps = self.work.canon_steps.saturating_add(work.0);
        self.work.canon_bytes = self.work.canon_bytes.saturating_add(work.1);
    }
}
