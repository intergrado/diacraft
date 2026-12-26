//! A paste that waits for a stencil's file in the browser: the window keeps the bytes and kind of the one format and where the paste goes, behind the card, and reads them again
//! when every file is ready or failed. Shapes of another drawing wait for the list of the stencils' shapes, by which their masters are known.

use std::sync::Arc;

use diacraft_engine::external::{self, Kind};
use diacraft_engine::stencil::store::rows;
use diacraft_engine::{EngineError, Received};
use diacraft_i18n::tl;

use super::super::ShapesOffer;
use super::super::special::offer_of_read;
use super::Ask;
use crate::app::DiacraftApp;
use crate::host::stencil_host::MOST_RERUNS;

impl DiacraftApp {
    /// A paste read a diagram whose `stencils` have not come: it waits for them with the card, where `asks` say. `reruns`: the times it has been read again so far.
    pub(super) fn wait_for_paste(&mut self, kind: Option<Kind>, bytes: Arc<[u8]>, stencils: &[&'static str], asks: Vec<Ask>, reruns: u8) {
        if self.stencil_host.is_none() {
            return;
        }
        if reruns >= MOST_RERUNS {
            self.set_notice(tl!("The diagram could not be pasted: it needed more stencils than a paste may wait for."));
            return;
        }
        self.gather_for_paste(stencils, kind, bytes, asks, reruns);
    }

    /// Every file is here, or could not be had: the bytes are read again and pasted where `asks` say. What failed stays a box, as in an open.
    pub(crate) fn paste_what_waited(&mut self, kind: Option<Kind>, bytes: &[u8], asks: Vec<Ask>, reruns: u8) {
        let Some(kind) = kind else { return self.read_ended(ShapesOffer::Shapes(bytes.to_vec()), asks) };
        match offer_of_read(kind, bytes, external::read(kind, bytes)) {
            ShapesOffer::Waits { kind, bytes, stencils } => self.wait_for_paste(Some(kind), bytes, &stencils, asks, reruns),
            offer => self.read_ended(offer, asks),
        }
    }

    /// The session cannot tell the shapes of `offer` before the list of the stencils' shapes is here, as `received` says: they wait for it with the card, where `asks` say. → whether
    /// they do.
    pub(super) fn shapes_wait(&mut self, offer: &ShapesOffer, received: &diacraft_engine::Result<Received>, asks: &[Ask]) -> bool {
        let (ShapesOffer::Shapes(bytes), Err(EngineError::NotLoaded { .. })) = (offer, received) else { return false };
        if self.stencil_host.is_none() {
            return false;
        }
        self.wait_for_paste(None, Arc::from(bytes.as_slice()), &[rows::ID], asks.to_vec(), 0);
        true
    }
}
