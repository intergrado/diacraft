//! The last check of `cargo xtask web-dpr`: the recovery copy of a tab that closed (`apps/diacraft-web/src/recovery_store.rs`), as a browser keeps it.
//!
//! The pages of the checks before this one drew nothing, so the browser's storage must be empty. A page then draws, is hidden and is ended with no word to the program. The next page has the copy
//! and offers it, and Discard takes it away for good. What the window shows is in its canvas, so the check reads what the browser holds: the keys that press Discard do it only while the card is
//! there.

use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{Cdp, evaluate, on_a_page, wait_started};

/// How long the check waits for the browser to hold what it should.
const KEPT_TIMEOUT: Duration = Duration::from_secs(60);

/// How long a page has to show what a key, a click or its start brings.
const PAUSE: Duration = Duration::from_millis(700);

/// The DevTools bit of the Ctrl key.
const CTRL: u32 = 2;

/// A place beside the splash, whose click takes it away, and the two corners of the shape that is drawn, in CSS pixels of a page of [`PAGE`].
const BESIDE_THE_SPLASH: (f64, f64) = (20.0, 640.0);
const SHAPE: [(f64, f64); 2] = [(560.0, 380.0), (680.0, 460.0)];

/// The size of the pages of this check, in CSS pixels.
const PAGE: (u32, u32) = (1200, 700);

/// What the browser keeps for the page.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::site) struct Kept {
    /// The names of its databases.
    pub(in crate::site) databases: Vec<String>,
    /// The keys of its `localStorage`.
    pub(in crate::site) local: Vec<String>,
    /// The ids of the recovery copies.
    pub(in crate::site) copies: Vec<String>,
}

/// Runs the check on pages of the address `url`: the lines to print, or the words of what was wrong.
pub(super) fn check(cdp: &mut Cdp, url: &str) -> Result<Vec<String>, String> {
    let copy = on_a_page(cdp, |cdp, session| {
        open(cdp, session, url)?;
        judge_empty(&kept(cdp, session)?)?;
        draw(cdp, session)?;
        // The first change makes the database, which a busy disk takes its time for. A page that is being left has none.
        wait_until(cdp, session, judge_ready)?;
        // Hidden and frozen: the page has no turn after the event that says so. Its end is then a tab whose process is gone.
        cdp.call(Some(session), "Page.setWebLifecycleState", json!({ "state": "frozen" }))?;
        thread::sleep(PAUSE);
        // The call has no answer: the page that would give one is gone.
        let _ = cdp.tell(Some(session), "Page.crash", json!({}));
        Ok(Vec::new())
    });
    copy.map_err(|e| format!("the page that draws: {e}"))?;
    let offered = |cdp: &mut Cdp, session: &str| -> Result<Vec<String>, String> {
        open(cdp, session, url)?;
        wait_until(cdp, session, |kept| judge_copies(kept, 1))?;
        // The browser answers in the order it was asked, so the window has its list by now, and shows the card in its next frame.
        thread::sleep(PAUSE);
        // The card's first two stops are Open and Discard.
        for (key, code) in [("Tab", 9), ("Tab", 9), ("Enter", 13)] {
            press(cdp, session, key, code, 0)?;
        }
        wait_until(cdp, session, |kept| judge_copies(kept, 0))?;
        Ok(Vec::new())
    };
    on_a_page(cdp, offered).map_err(|e| format!("the next page: {e}"))?;
    let after = |cdp: &mut Cdp, session: &str| -> Result<Vec<String>, String> {
        open(cdp, session, url)?;
        wait_until(cdp, session, |kept| judge_copies(kept, 0))?;
        Ok(Vec::new())
    };
    on_a_page(cdp, after).map_err(|e| format!("the page after Discard: {e}"))?;
    Ok(vec![
        "pages that drew nothing left the browser's storage empty".to_owned(),
        "a page that drew, was hidden and ended left a copy, and the next page offered it".to_owned(),
        "Discard took it away for good".to_owned(),
    ])
}

/// The script that reads a [`Kept`], as JSON. It opens the database only when there is one: opening makes one.
pub(in crate::site) fn kept_script() -> String {
    "(async () => { const databases = (await indexedDB.databases()).map((d) => d.name); let copies = []; \
     if (databases.includes('diacraft')) { copies = await new Promise((done, failed) => { const open = indexedDB.open('diacraft'); \
     open.onerror = () => failed(open.error); open.onsuccess = () => { const db = open.result; \
     const keys = db.transaction('recovery_info').objectStore('recovery_info').getAllKeys(); \
     keys.onerror = () => failed(keys.error); keys.onsuccess = () => { db.close(); done(keys.result); }; }; }); } \
     return JSON.stringify({ databases, local: Object.keys(localStorage), copies }); })()"
        .to_owned()
}

/// Reads what [`kept_script`] gave.
pub(in crate::site) fn parse_kept(text: &str) -> Result<Kept, String> {
    let value: Value = serde_json::from_str(text).map_err(|e| format!("the page's answer is not JSON: {e}"))?;
    let words = |key: &str| -> Result<Vec<String>, String> {
        let list = value.get(key).and_then(Value::as_array).ok_or_else(|| format!("the page's answer has no {key}"))?;
        list.iter().map(|word| word.as_str().map(str::to_owned).ok_or_else(|| format!("the page's answer has {key} that are no text"))).collect()
    };
    Ok(Kept { databases: words("databases")?, local: words("local")?, copies: words("copies")? })
}

/// Whether pages that drew nothing left nothing.
pub(in crate::site) fn judge_empty(kept: &Kept) -> Result<(), String> {
    if kept.databases.is_empty() && kept.local.is_empty() {
        return Ok(());
    }
    Err(format!("nothing was drawn, and the browser keeps the databases [{}] and the keys [{}]", kept.databases.join(", "), kept.local.join(", ")))
}

/// Whether the browser has the database that a copy goes into.
pub(in crate::site) fn judge_ready(kept: &Kept) -> Result<(), String> {
    if kept.databases.iter().any(|name| name == "diacraft") {
        return Ok(());
    }
    Err(format!("a shape was drawn, and the browser has no database for its copy: [{}]", kept.databases.join(", ")))
}

/// Whether the browser keeps `want` recovery copies and nothing it should not.
pub(in crate::site) fn judge_copies(kept: &Kept, want: usize) -> Result<(), String> {
    if kept.copies.len() == want {
        Ok(())
    } else {
        Err(format!("the browser keeps {} recovery copies, not {want}: [{}]", kept.copies.len(), kept.copies.join(", ")))
    }
}

/// Opens the app at `url` in a page of [`PAGE`], and waits until its start has settled.
fn open(cdp: &mut Cdp, session: &str, url: &str) -> Result<(), String> {
    let (width, height) = PAGE;
    cdp.call(
        Some(session),
        "Emulation.setDeviceMetricsOverride",
        json!({ "mobile": false, "width": width, "height": height, "deviceScaleFactor": 1.0 }),
    )?;
    cdp.call(Some(session), "Page.navigate", json!({ "url": url }))?;
    wait_started(cdp, session)?;
    thread::sleep(PAUSE);
    Ok(())
}

fn kept(cdp: &mut Cdp, session: &str) -> Result<Kept, String> {
    let text = evaluate(cdp, session, &kept_script())?.ok_or("the page gave no answer about what the browser keeps")?;
    parse_kept(&text)
}

/// Looks until `judge` is content with what the browser keeps, for [`KEPT_TIMEOUT`] at the longest.
fn wait_until(cdp: &mut Cdp, session: &str, judge: impl Fn(&Kept) -> Result<(), String>) -> Result<(), String> {
    let started = Instant::now();
    loop {
        let verdict = kept(cdp, session).and_then(|kept| judge(&kept));
        if verdict.is_ok() || started.elapsed() > KEPT_TIMEOUT {
            return verdict;
        }
        thread::sleep(Duration::from_millis(250));
    }
}

/// Draws a rectangle as a person does: a click takes the splash away, Ctrl+8 takes the tool, and a drag draws.
fn draw(cdp: &mut Cdp, session: &str) -> Result<(), String> {
    for kind in ["mouseMoved", "mousePressed", "mouseReleased"] {
        point(cdp, session, kind, BESIDE_THE_SPLASH)?;
    }
    thread::sleep(PAUSE);
    press(cdp, session, "8", 56, CTRL)?;
    let [from, to] = SHAPE;
    let middle = (f64::midpoint(from.0, to.0), f64::midpoint(from.1, to.1));
    for (kind, at) in [("mouseMoved", from), ("mousePressed", from), ("mouseMoved", middle), ("mouseMoved", to), ("mouseReleased", to)] {
        point(cdp, session, kind, at)?;
        // A frame for each, as a hand gives.
        thread::sleep(Duration::from_millis(100));
    }
    thread::sleep(PAUSE);
    Ok(())
}

fn point(cdp: &mut Cdp, session: &str, kind: &str, (x, y): (f64, f64)) -> Result<(), String> {
    let clicks = u32::from(kind != "mouseMoved");
    let params = json!({ "type": kind, "x": x, "y": y, "button": "left", "buttons": u32::from(kind != "mouseReleased"), "clickCount": clicks });
    cdp.call(Some(session), "Input.dispatchMouseEvent", params).map(drop)
}

fn press(cdp: &mut Cdp, session: &str, key: &str, code: u32, modifiers: u32) -> Result<(), String> {
    let name = if key.len() == 1 { format!("Digit{key}") } else { key.to_owned() };
    for kind in ["rawKeyDown", "keyUp"] {
        let params = json!({ "type": kind, "key": key, "code": name, "windowsVirtualKeyCode": code, "modifiers": modifiers });
        cdp.call(Some(session), "Input.dispatchKeyEvent", params)?;
        thread::sleep(Duration::from_millis(100));
    }
    thread::sleep(PAUSE);
    Ok(())
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/site/dpr/recover/tests.rs"]
mod tests;
