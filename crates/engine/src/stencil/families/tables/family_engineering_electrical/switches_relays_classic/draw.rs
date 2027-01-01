//! Our own figures of this stencil's masters, written from the words of each look in its spec (M18) and the points it records (`facts.rs`).

use super::super::kit::Cv;

pub(in crate::stencil) fn mercury_switch_2(c: &mut Cv) {
    super::super::mercury::switch(c);
}

pub(in crate::stencil) fn pressure_actuated(c: &mut Cv) {
    super::super::switches_relays::draw::pressure_actuated(c);
}

pub(in crate::stencil) fn fuse(c: &mut Cv) {
    super::super::switches_relays::draw::fuse(c);
}

pub(in crate::stencil) fn circuit_breaker(c: &mut Cv) {
    super::super::switches_relays::draw::circuit_breaker_contact(c);
}
