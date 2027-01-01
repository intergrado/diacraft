use std::collections::BTreeMap;
use std::fmt::Debug;

use super::PageShapes;
use crate::test_support::entries::Facts;
use crate::test_support::in_order::in_order;

impl PageShapes {
    /// How many shapes of the page had items that tier 3 found stale.
    pub fn stale_shapes(&self) -> usize {
        self.stale.len()
    }

    /// What the entry says of the page, and what it says of each shape by its `ID`. Every field is named, so that a field added to the entry is given a place here.
    pub(crate) fn facts(&self) -> (Facts, BTreeMap<u32, Facts>) {
        let PageShapes {
            source,
            ordinals,
            marked_groups,
            kept,
            faces,
            groups,
            left_to_master,
            elements,
            high_water,
            copies,
            tier2,
            shape_colour_formulas,
            run_colour_rows,
            stale,
            stale_links,
            given_alt,
            natives,
            face_words,
            names,
            words,
            top_words,
            default_margins,
            held_page: _,
            once_groups: _,
            kept_routes,
            page_id,
            own_layers,
            comment_places,
            comment_total,
            group_glue,
            given,
            unrouted,
            read: _,
        } = self;
        let page = vec![
            ("source", in_order(source)),
            ("groups with places of their members", in_order(marked_groups)),
            ("elements kept", in_order(kept)),
            ("faces", in_order(faces)),
            ("elements", in_order(elements)),
            ("high-water mark", in_order(high_water)),
            ("copies", in_order(copies)),
            ("page", in_order(page_id)),
            ("layers of its own", in_order(own_layers)),
            ("places of the comments", in_order(comment_places)),
            ("annotations", in_order(comment_total)),
        ];
        let mut shapes: BTreeMap<u32, Facts> = BTreeMap::new();
        let mut say = |id: &u32, name: &'static str, fact: &dyn Debug| shapes.entry(*id).or_default().push((name, in_order(fact)));
        ordinals.iter().for_each(|(id, fact)| say(id, "ordinal", fact));
        groups.iter().for_each(|id| say(id, "a group in the file", &true));
        left_to_master.iter().for_each(|left| say(&left.id, "left to the master of the group", &left.group));
        tier2.iter().for_each(|id| say(id, "data of DiaCraft's", &true));
        shape_colour_formulas.iter().for_each(|((id, cell), fact)| say(id, "colour formula", &(cell, fact)));
        run_colour_rows.iter().for_each(|(id, fact)| say(id, "rows with colours of their own", fact));
        stale.iter().for_each(|(id, fact)| say(id, "stale items", fact));
        stale_links.iter().for_each(|(id, fact)| say(id, "stale link", fact));
        given_alt.iter().for_each(|fact| say(&fact.id, "alternative text it was given", fact));
        natives.iter().for_each(|(id, fact)| say(id, "outputs of the markup", fact));
        face_words.iter().for_each(|(id, fact)| say(id, "words on the face", fact));
        names.iter().for_each(|(id, fact)| say(id, "name of the markup", fact));
        words.iter().for_each(|(id, fact)| say(id, "block of the words", fact));
        top_words.iter().for_each(|id| say(id, "words at the top by default", &true));
        default_margins.iter().for_each(|(id, sides)| say(id, "margins by default", sides));
        kept_routes.iter().for_each(|(id, fact)| say(id, "route", fact));
        unrouted.iter().for_each(|(id, skew)| say(id, "no path in the file", skew));
        group_glue.iter().for_each(|(id, fact)| say(id, "glue of the group", fact));
        given.iter().for_each(|(id, fact)| say(id, "names of the group", fact));
        shapes.values_mut().for_each(|facts| facts.sort());
        (page, shapes)
    }
}
