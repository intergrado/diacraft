//! The lamp of Scroll Lock on the keyboard of an X server, read through the server's keyboard extension.
//!
//! The lamp and not a modifier: which modifier the key locks differs from one keyboard layout to the next, and most layouts lock none. The lamp has one name in all of them.

use x11rb::connection::Connection as _;
use x11rb::protocol::xkb;
use x11rb::protocol::xproto::{Atom, ConnectionExt as _};
use x11rb::rust_connection::RustConnection;

/// The lamp's name in every keyboard description.
const NAME: &[u8] = b"Scroll Lock";

/// The most waiting events one reading lets go of.
const MOST_EVENTS: usize = 1024;

/// A connection to the X server that `DISPLAY` names, and the lamp's name there.
pub struct Lamp {
    connection: RustConnection,
    name: Atom,
}

impl Lamp {
    /// `None` when there is no X server, or none with the keyboard extension.
    pub fn open() -> Option<Lamp> {
        let (connection, _) = x11rb::connect(None).ok()?;
        if !xkb::use_extension(&connection, 1, 0).ok()?.reply().ok()?.supported {
            return None;
        }
        let name = connection.intern_atom(false, NAME).ok()?.reply().ok()?.atom;
        Some(Lamp { connection, name })
    }

    /// Whether the lamp is on. `None` when the keyboard has no lamp of this name, or the server does not say.
    pub fn is_lit(&self) -> Option<bool> {
        // The server tells every client of a changed keyboard layout, asked for or not: those events would pile up.
        for _ in 0..MOST_EVENTS {
            if !matches!(self.connection.poll_for_event(), Ok(Some(_))) {
                break;
            }
        }
        let (keyboard, class, feedback) = (xkb::ID::USE_CORE_KBD.into(), xkb::LedClass::DFLT_XI_CLASS, xkb::ID::DFLT_XI_ID);
        let lamp = xkb::get_named_indicator(&self.connection, keyboard, class, feedback, self.name).ok()?.reply().ok()?;
        lamp.found.then_some(lamp.on)
    }
}
