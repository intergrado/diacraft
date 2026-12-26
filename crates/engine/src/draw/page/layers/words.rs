//! The words of the refusals of a locked layer and of a layer that allows no glue.

use super::Layer;

/// The words of a refusal to `what` (`formatted`, `resized`, ...) the group `group` through its member `member`, which is on the locked layer `layer`.
pub(crate) fn locked_member_words(group: u32, member: u32, layer: &Layer, what: &str) -> String {
    format!(
        crate::said!(
            // i18n: what = formatted | changed | resized | assigned to layers
            "shape {member} in group {group} is on layer {ix} (\"{name}\"), which is locked: a group is not {what} through a member on a locked layer, since a shape on a locked layer is not \
             edited; unlock the layer first"
        ),
        member = member,
        group = group,
        ix = layer.ix,
        name = crate::text::shown(&layer.name, 64),
        what = what
    )
}

/// The words of [`super::refuse_locked_in_group`]'s refusal to `what` the group `group`, whose member `member` is on the locked layer `layer`.
pub(super) fn whole_group_words(group: u32, member: u32, layer: &Layer, what: &str) -> String {
    format!(
        crate::said!(
            // i18n: what = deleted | cut | ungrouped | changed | moved
            "shape {member} in group {group} is on layer {ix} (\"{name}\"), which is locked: a group that holds a shape on a locked layer is not {what}, since that shape is not moved, \
             deleted or edited; unlock the layer first"
        ),
        member = member,
        group = group,
        ix = layer.ix,
        name = crate::text::shown(&layer.name, 64),
        what = what
    )
}

/// The words of [`super::refuse_locked_followers`]'s refusal, for the shape `id` on the locked layer `layer`.
pub(crate) fn follower_words(id: u32, layer: &Layer, what: &str) -> String {
    format!(
        crate::said!(
            // i18n: what = moved | deleted | cut | flipped | turned | grouped | ungrouped | reordered | added to a group | added to the group | removed from the group | sized | resized | changed
            "shape {id} is on layer {ix} (\"{name}\"), which is locked: it would be {what} with the shapes named, as a member of a container, a callout tied to one or a label of a connector, and a shape on a \
             locked layer is not moved or edited; unlock the layer first"
        ),
        id = id,
        ix = layer.ix,
        name = crate::text::shown(&layer.name, 64),
        what = what
    )
}

/// The words of a refusal of an edit of shape `id`, which is on the locked layer `layer`.
pub fn locked_words(id: u32, layer: &Layer) -> String {
    format!(
        crate::said!(
            "shape {id} is on layer {ix} (\"{name}\"), which is locked: a shape on a locked layer is not selected, moved or edited; unlock the layer first"
        ),
        id = id,
        ix = layer.ix,
        name = crate::text::shown(&layer.name, 64)
    )
}

/// The words of a refusal to glue a connector to shape `id`, whose layers allow no glue; `layer` is the first of them.
pub(crate) fn glue_words(id: u32, layer: &Layer) -> String {
    format!(
        crate::said!(
            "shape {id} is on layer {ix} (\"{name}\"), whose Glue box is off: a connector is not glued to a shape whose layers allow no glue; tick Glue for the layer first"
        ),
        id = id,
        ix = layer.ix,
        name = crate::text::shown(&layer.name, 64)
    )
}
