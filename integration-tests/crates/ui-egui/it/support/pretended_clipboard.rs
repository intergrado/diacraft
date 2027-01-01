//! The pretended clipboard of the window's tests as the paste reads it, under the format names of the system it stands for.

use std::collections::BTreeMap;
use std::time::Instant;

use diacraft_clipboard::{
    Backend, Capabilities, ClipboardError, FILE_LIST_MAC_NAME, Format, Item, PNG_MAC_NAME, TEXT_MAC_NAME, TEXT_MIME_NAMES, Written,
};
use diacraft_ui_egui::system_clipboard::Platform;

/// What the pretended clipboard holds, as a backend for the portable read: whose it is, the window that reads, and the system whose format names it lists and
/// answers to. The content is held under the names that X11 and Wayland give it, which are the names the tests write.
pub(crate) struct Seen<'a> {
    pub(crate) held: &'a BTreeMap<String, Vec<u8>>,
    pub(crate) owner: Option<u32>,
    pub(crate) window: u32,
    pub(crate) platform: Platform,
}

impl Backend for Seen<'_> {
    fn capabilities(&self) -> Capabilities {
        Capabilities { name: "desk" }
    }

    fn write(&mut self, _item: Item, _deadline: Instant) -> Result<Written, ClipboardError> {
        Err(ClipboardError::Closed)
    }

    fn formats(&mut self, _deadline: Instant) -> Result<Vec<String>, ClipboardError> {
        Ok(self.held.keys().map(|held| name_on(self.platform, held).to_owned()).collect())
    }

    fn read(&mut self, format: &Format, cap: usize, _deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError> {
        let wanted = match self.platform {
            Platform::Mac => Some(format.mac_name()),
            Platform::Windows if *format == Format::FileList => Some("CF_HDROP"),
            _ => format.mime_names().first().copied(),
        };
        let found = wanted.and_then(|wanted| self.held.iter().find(|(held, _)| name_on(self.platform, held) == wanted));
        match found {
            Some((_, bytes)) if bytes.len() > cap => Err(ClipboardError::TooLarge { limit: cap }),
            found => Ok(found.map(|(_, bytes)| bytes.clone())),
        }
    }

    fn owns(&mut self, _deadline: Instant) -> Result<bool, ClipboardError> {
        Ok(self.owner == Some(self.window))
    }
}

/// The name that the content held as `held` goes under on `platform`. Only a Mac's names differ here: the formats of Windows hold other bytes too
/// (`CF_HTML`, and `DROPFILES` under `CF_HDROP`), which a test composes itself. A name a Mac has none for stays as it is, and a paste there passes over it.
fn name_on(platform: Platform, held: &str) -> &str {
    if platform != Platform::Mac {
        return held;
    }
    match held {
        "image/png" => PNG_MAC_NAME,
        "image/svg+xml" => "public.svg-image",
        "image/tiff" => "public.tiff",
        "image/jpeg" => "public.jpeg",
        "image/bmp" => "com.microsoft.bmp", // brand-ok: the type name macOS defines for a bitmap file
        "application/pdf" => "com.adobe.pdf",
        "text/html" => "public.html",
        "text/rtf" => "public.rtf",
        "text/uri-list" => FILE_LIST_MAC_NAME,
        "application/x-diacraft-shapes" => "app.diacraft.shapes",
        "application/web;type=\"custom/formatmap\"" => "org.w3.web-custom-format.map",
        "application/web;type=\"custom/format0\"" => "org.w3.web-custom-format.type-0",
        name if TEXT_MIME_NAMES.contains(&name) => TEXT_MAC_NAME,
        other => other,
    }
}
