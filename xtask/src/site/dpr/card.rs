//! A check of `cargo xtask web-dpr` after the canvas's: the card that says the program has stopped (`apps/diacraft-web/loader.js`, part 5), as a browser shows it.
//!
//! It runs on a page of its own with the program started: an ordinary error shows no card, a WebAssembly trap shows it with Reload focused and the canvas inert, the program then
//! hears no key and its leave guard is not asked, a second fault changes nothing, and Reload starts the program again.

use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{CANVAS_ID, Cdp, START_TIMEOUT, evaluate, wait_started};

/// The ids of the card and of its button (`index.html`; a test holds them equal).
pub(in crate::site) const CARD_ID: &str = "diacraft_stopped";
pub(in crate::site) const RELOAD_ID: &str = "diacraft_reload";

/// What the panic said, as the page's hook leaves it for the card.
const SAID: &str = "panicked at web-dpr.rs:1:1: a fault made by the check";

/// The events the program listens to that the card ends: a listener added after the loader's notes each it hears.
const HEAR: &str = "(() => { window.diacraftDprHeard = []; for (const [at, name] of [[window, 'beforeunload'], [document, 'keydown']]) { \
     at.addEventListener(name, () => window.diacraftDprHeard.push(name)); } return 'listening'; })()";

/// Sends one of each of those events, and says which the listener heard.
const HEARD: &str = "(() => { window.diacraftDprHeard = []; window.dispatchEvent(new Event('beforeunload', { cancelable: true })); \
     document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'a', bubbles: true })); return window.diacraftDprHeard.join(' '); })()";

/// What the page shows of the card.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::site) struct Card {
    pub(in crate::site) shown: bool,
    /// The id of the element that has the focus, empty when none has one.
    pub(in crate::site) focus: String,
    /// Whether the canvas is `inert`.
    pub(in crate::site) inert: bool,
    /// The text of the panic's line, empty when the line does not show.
    pub(in crate::site) said: String,
}

/// Runs the check on `session`, a page that has started the app: the lines to print, or the words of what was wrong.
pub(super) fn check(cdp: &mut Cdp, session: &str) -> Result<Vec<String>, String> {
    evaluate(cdp, session, HEAR)?;
    hears(cdp, session, "beforeunload keydown")?;
    evaluate(cdp, session, &throw_script("Error"))?;
    judge_running(&look_at_card(cdp, session)?).map_err(|e| format!("after an ordinary error: {e}"))?;
    let words = format!("(() => {{ window.diacraftStopped = {}; return 'set'; }})()", json!(SAID));
    evaluate(cdp, session, &words)?;
    evaluate(cdp, session, &throw_script("WebAssembly.RuntimeError"))?;
    judge_stopped(&look_at_card(cdp, session)?, SAID).map_err(|e| format!("after a trap: {e}"))?;
    hears(cdp, session, "").map_err(|e| format!("after a trap: {e}"))?;
    evaluate(cdp, session, "(() => { window.diacraftStopped = 'a second fault'; return 'set'; })()")?;
    evaluate(cdp, session, &throw_script("WebAssembly.RuntimeError"))?;
    judge_stopped(&look_at_card(cdp, session)?, SAID).map_err(|e| format!("after a second trap: {e}"))?;
    reload(cdp, session)?;
    judge_running(&look_at_card(cdp, session)?).map_err(|e| format!("after Reload: {e}"))?;
    Ok(vec![
        "an ordinary error shows no card".to_owned(),
        "a trap shows it, with Reload focused, the canvas inert and the keys and the leave guard held back".to_owned(),
        "a second trap changes nothing, and Reload starts the program again".to_owned(),
    ])
}

/// Whether the listener of [`HEAR`] heard `want` of the two events that were sent.
fn hears(cdp: &mut Cdp, session: &str, want: &str) -> Result<(), String> {
    let heard = evaluate(cdp, session, HEARD)?.unwrap_or_default();
    if heard == want { Ok(()) } else { Err(format!("a listener of the program heard `{heard}` of the events sent, not `{want}`")) }
}

/// The script that reports, at the window, an error of the constructor `error` that nobody caught.
pub(in crate::site) fn throw_script(error: &str) -> String {
    format!("(() => {{ window.dispatchEvent(new ErrorEvent('error', {{ error: new {error}('web-dpr') }})); return 'thrown'; }})()")
}

/// The script that reads a [`Card`]: what the page shows, as JSON.
pub(in crate::site) fn probe_script() -> String {
    format!(
        "(() => {{ const card = document.getElementById('{CARD_ID}'); const canvas = document.getElementById('{CANVAS_ID}'); \
         const line = document.getElementById('diacraft_said_line'); \
         return JSON.stringify({{shown: !!card && !card.hidden && card.getClientRects().length > 0, focus: document.activeElement ? document.activeElement.id : '', \
         inert: !!canvas && canvas.inert, said: line && !line.hidden ? line.textContent : ''}}); }})()"
    )
}

/// Reads what [`probe_script`] gave.
pub(in crate::site) fn parse_card(text: &str) -> Result<Card, String> {
    let value: Value = serde_json::from_str(text).map_err(|e| format!("the page's answer is not JSON: {e}"))?;
    let flag = |key: &str| value.get(key).and_then(Value::as_bool).ok_or_else(|| format!("the page's answer has no {key}"));
    let word = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| format!("the page's answer has no {key}"));
    Ok(Card { shown: flag("shown")?, focus: word("focus")?, inert: flag("inert")?, said: word("said")? })
}

/// Whether the page of a running program is as it should be: no card, and a canvas that takes the pointer.
pub(in crate::site) fn judge_running(card: &Card) -> Result<(), String> {
    if card.shown {
        return Err("the card shows on a page whose program has not stopped".to_owned());
    }
    if card.inert {
        return Err("the canvas of a running program is inert".to_owned());
    }
    Ok(())
}

/// Whether the page of a stopped program is as it should be: the card, Reload focused, the canvas inert and `said` in the line.
pub(in crate::site) fn judge_stopped(card: &Card, said: &str) -> Result<(), String> {
    if !card.shown {
        return Err("the card does not show".to_owned());
    }
    if card.focus != RELOAD_ID {
        return Err(format!("the focus is on `{}`, not on Reload", card.focus));
    }
    if !card.inert {
        return Err("the canvas is not inert".to_owned());
    }
    if card.said != said {
        return Err(format!("the line has the words `{}`, not `{said}`", card.said));
    }
    Ok(())
}

fn look_at_card(cdp: &mut Cdp, session: &str) -> Result<Card, String> {
    let text = evaluate(cdp, session, &probe_script())?.ok_or("the page gave no answer about its card")?;
    parse_card(&text)
}

/// Clicks Reload with the mouse, as a person does, and waits until a new page has started the program.
fn reload(cdp: &mut Cdp, session: &str) -> Result<(), String> {
    let centre = format!(
        "(() => {{ window.diacraftDprOld = true; const r = document.getElementById('{RELOAD_ID}').getBoundingClientRect(); \
         return JSON.stringify([r.x + r.width / 2, r.y + r.height / 2]); }})()"
    );
    let text = evaluate(cdp, session, &centre)?.ok_or("Reload has no place on the page")?;
    let (x, y): (f64, f64) = serde_json::from_str(&text).map_err(|e| format!("the place of Reload is not two numbers: {e}"))?;
    for kind in ["mouseMoved", "mousePressed", "mouseReleased"] {
        cdp.call(Some(session), "Input.dispatchMouseEvent", json!({ "type": kind, "x": x, "y": y, "button": "left", "clickCount": 1 }))?;
    }
    let started = Instant::now();
    // The old page answers until the new one is there: the mark set on it says which is which.
    while evaluate(cdp, session, "String(window.diacraftDprOld !== true)").ok().flatten().as_deref() != Some("true") {
        if started.elapsed() > START_TIMEOUT {
            return Err("the click on Reload did not load the page again".to_owned());
        }
        thread::sleep(Duration::from_millis(250));
    }
    wait_started(cdp, session)
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/site/dpr/card/tests.rs"]
mod tests;
