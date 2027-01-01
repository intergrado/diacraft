//! What the entry of a page holds in memory beside the drawing, each allocation once.

use std::sync::Arc;

use diacraft_doc::Shape;

use super::PageShapes;
use super::kept_routes::KeptRoute;
use crate::ext::fingerprint::Key;
use crate::figures::Weight;
use crate::read::styling::words::Area;

impl PageShapes {
    /// The shapes that this entry holds and the drawing does not.
    pub(crate) fn shapes_beside(&self) -> impl Iterator<Item = &Arc<Shape>> {
        self.left_to_master.iter().filter_map(|left| left.shape.as_ref())
    }

    /// Weighs the lists and the maps of this entry, without [`PageShapes::shapes_beside`] and without the page that it holds beside the drawing: a read gives the drawing's own. (Every field is
    /// named, so that a field added to the entry is given its place here.)
    pub(crate) fn weigh(&self, weight: &mut Weight) {
        let PageShapes {
            source: _,
            ordinals,
            marked_groups,
            kept,
            faces,
            groups,
            once_groups,
            left_to_master,
            elements: _,
            high_water: _,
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
            kept_routes,
            page_id: _,
            own_layers: _,
            comment_places,
            comment_total: _,
            group_glue,
            given,
            unrouted,
            read: _,
        } = self;
        [marked_groups, groups, once_groups, tier2, top_words].into_iter().for_each(|ids| weight.set(ids));
        [kept, copies, comment_places].into_iter().for_each(|places| weight.places(places));
        weight.map(ordinals);
        weight.map(names);
        weight.map(default_margins);
        weight.map(face_words);
        weight.map(group_glue);
        weight.places(faces);
        weight.places(left_to_master);
        weight.places(stale_links);
        weight.map(natives);
        natives.values().for_each(|native| weight.map(&native.cells));
        natives.values().flat_map(|native| native.cells.keys()).for_each(|name| weight.string(name));
        weight.map(words);
        words.values().filter_map(|words| words.block.area()).for_each(|area| weight.held_once(area, formulas_of_an_area));
        weight.map(given);
        given.values().flat_map(|name| [&name.drawn, &name.given]).for_each(|name| weight.text(name));
        weight.places(unrouted);
        unrouted.iter().filter_map(|(_, skew)| skew.as_ref()).for_each(|skew| weight.skew(skew));
        weight.map(stale);
        stale.values().for_each(|keys| weight.places(keys));
        stale.values().flatten().for_each(|key| stale_key(weight, key));
        weight.places(given_alt);
        given_alt.iter().for_each(|given| weight.places(&given.rows));
        weight.map(shape_colour_formulas);
        shape_colour_formulas.values().for_each(|formula| weight.text(formula));
        weight.map(run_colour_rows);
        run_colour_rows.values().for_each(|rows| weight.shared_places(rows));
        weight.held_once(kept_routes, |weight, routes| {
            weight.map(routes);
            routes.values().for_each(|route| kept_route(weight, route));
        });
    }
}

/// The letters of a key that are its own.
fn stale_key(weight: &mut Weight, key: &Key) {
    match key {
        Key::Cell(name) => weight.string(name),
        Key::Section(section) => weight.section_name(&section.name),
        Key::Text | Key::Format | Key::Name | Key::Vsdx | Key::Foreign | Key::Master | Key::AsMaster => {}
    }
}

fn formulas_of_an_area(weight: &mut Weight, area: &Area) {
    [&area.width, &area.left, &area.middle, &area.right].into_iter().for_each(|formula| weight.string(formula));
}

fn kept_route(weight: &mut Weight, route: &KeptRoute) {
    weight.places(&route.corners);
    weight.places(&route.jumps);
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/index/page_shapes/weight/tests.rs"]
mod tests;
