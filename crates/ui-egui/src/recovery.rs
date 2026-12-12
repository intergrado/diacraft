//! Desktop AutoRecover. Timers use the testable window clock; package work is a worker job.

use std::path::{Path, PathBuf};
use std::sync::{Weak, mpsc};
use std::time::Duration;

use diacraft_engine::doc::Document;
use egui::{Context, Id};

use crate::app::DiacraftApp;
use crate::theme::Tokens;

#[path = "recovery/store.rs"]
mod store;
use store::{Record, Slot, Snapshot};

enum Finished {
    Scan(Result<Vec<Record>, String>),
    Write { slot: Slot, version: Weak<Document>, result: Result<(), String> },
    Read { record: Record, result: Result<(std::fs::File, diacraft_engine::recovery::Recovered), String> },
    Discard { path: PathBuf, result: Result<(), String> },
}

#[derive(Default)]
pub(crate) struct Recovery {
    root: Option<PathBuf>,
    slot: Option<Slot>,
    slot_path: Option<PathBuf>,
    worker: Option<mpsc::Receiver<Finished>>,
    deadline: Option<Duration>,
    interval: u16,
    saved_version: Weak<Document>,
    records: Vec<Record>,
    scan: bool,
    offers_open: bool,
    opened_record: Option<(Record, std::fs::File)>,
    error: Option<String>,
}

impl DiacraftApp {
    /// Enable desktop recovery under a private application state directory.
    pub fn with_recovery(mut self, root: PathBuf) -> Self {
        self.recovery.root = Some(root);
        self.recovery.scan = true;
        self
    }

    pub(crate) fn recovery_interval(&self) -> u16 {
        self.prefs().map_or(10, |profile| profile.get().interface.recovery_minutes.min(60))
    }

    pub(crate) fn set_recovery_interval(&mut self, minutes: u16) {
        if let Some(profile) = self.prefs_mut() {
            profile.update(|prefs| prefs.interface.recovery_minutes = minutes);
        }
    }

    pub(crate) fn recovery_enabled(&self) -> bool {
        self.recovery.root.is_some()
    }

    pub(crate) fn recovery_available(&self) -> bool {
        !self.recovery.records.is_empty()
    }

    pub(crate) fn show_recovery(&mut self) {
        self.recovery.offers_open = self.recovery_available();
    }

    pub(crate) fn recovery_modal_open(&self) -> bool {
        self.recovery.offers_open
    }

    /// A saved or intentionally replaced drawing is no longer a recovery candidate.
    pub(crate) fn retire_recovery(&mut self) {
        self.retire_checkpoint();
        if let Some((record, lock)) = self.recovery.opened_record.take()
            && let Some(path) = record.drawing.parent()
        {
            match Slot::retire(path) {
                Ok(()) => {
                    self.recovery.records.retain(|item| item.drawing != record.drawing);
                    drop(lock);
                    if let Some(root) = self.recovery.root.clone() {
                        cleanup(move || store::discard(&root, &record));
                    }
                }
                Err(why) => {
                    self.recovery.opened_record = Some((record, lock));
                    self.set_notice(&format!("Could not retire the opened recovery: {why}"));
                }
            }
        }
    }

    fn retire_checkpoint(&mut self) {
        if let Some(path) = self.recovery.slot_path.take()
            && let Err(why) = Slot::retire(&path)
        {
            self.recovery.slot_path = Some(path);
            self.set_notice(&format!("Could not retire the recovery copy: {why}"));
            return;
        }
        if let Some(slot) = self.recovery.slot.take() {
            purge(slot);
        }
        self.recovery.deadline = None;
        self.recovery.saved_version = Weak::new();
    }

    fn recovery_work(&mut self, ctx: &Context, work: impl FnOnce() -> Finished + Send + 'static) {
        let (send, receive) = mpsc::channel();
        let wake = ctx.clone();
        let result = std::thread::Builder::new().name("diacraft-recovery".to_owned()).spawn(move || {
            let result = work();
            // The window may have closed while its snapshot was being written.
            let _ = send.send(result);
            wake.request_repaint();
        });
        if result.is_ok() {
            self.recovery.worker = Some(receive);
        } else {
            self.set_notice("The recovery worker could not start.");
        }
    }

    pub(crate) fn advance_recovery(&mut self, ctx: &Context) {
        let Some(root) = self.recovery.root.clone() else { return };
        if let Some(worker) = &self.recovery.worker {
            match worker.try_recv() {
                Ok(loaded) => {
                    self.recovery.worker = None;
                    self.recovery_finished(loaded);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.recovery.worker = None;
                    self.set_notice("The recovery worker stopped before it could finish.");
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.recovery.scan {
            self.recovery.scan = false;
            self.recovery_work(ctx, move || Finished::Scan(store::list(&root).map_err(|why| why.to_string())));
            return;
        }
        let interval = self.recovery_interval();
        if !self.session().is_dirty() {
            self.retire_recovery();
            return;
        }
        if interval == 0 {
            self.retire_checkpoint();
            return;
        }
        let now = self.clock.now();
        let wait = Duration::from_secs(u64::from(interval) * 60);
        if self.recovery.interval != interval {
            self.recovery.deadline = None;
            self.recovery.interval = interval;
        }
        let deadline = *self.recovery.deadline.get_or_insert(now.saturating_add(wait));
        if let Some(left) = deadline.checked_sub(now).filter(|left| !left.is_zero()) {
            ctx.request_repaint_after(left);
            return;
        }
        if self.recovery.worker.is_some() {
            return;
        }
        self.recovery.deadline = Some(now.saturating_add(wait));
        let version = self.session().document_version();
        if version.ptr_eq(&self.recovery.saved_version) {
            ctx.request_repaint_after(wait);
            return;
        }
        let Some(capture) = self.session().recovery_capture() else { return };
        let snapshot = Snapshot {
            title: diacraft_engine::shown(&self.display_name(), 128),
            original: self.session().path().and_then(Path::to_str).map(|name| diacraft_engine::shown(name, 2048)),
            saved: self
                .session()
                .now()
                .and_then(|seconds| jiff::Timestamp::from_second(seconds).ok())
                .unwrap_or_else(jiff::Timestamp::now)
                .to_string(),
        };
        // Creating only an empty slot is cheap. Hold the slot while sending file bytes to the worker.
        let slot = match self.recovery.slot.take().map(Ok).unwrap_or_else(|| Slot::create(&root)) {
            Ok(slot) => slot,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                let retry = Duration::from_secs(2);
                self.recovery.deadline = Some(now.saturating_add(retry));
                ctx.request_repaint_after(retry);
                return;
            }
            Err(error) => {
                self.set_notice(&format!("Could not create a recovery slot: {error}"));
                return;
            }
        };
        let mut slot = slot;
        self.recovery.slot_path = Some(slot.path().to_path_buf());
        self.recovery_work(ctx, move || {
            let result = diacraft_engine::guard::catch_panic(|| {
                slot.write(&snapshot, |path| capture.write(path).map_err(std::io::Error::other)).map_err(|why| why.to_string())
            })
            .unwrap_or_else(|why| Err(why));
            Finished::Write { slot, version, result }
        });
    }

    fn recovery_finished(&mut self, finished: Finished) {
        match finished {
            Finished::Scan(Ok(records)) => {
                self.recovery.offers_open = !records.is_empty();
                self.recovery.records = records;
            }
            Finished::Scan(Err(error)) => self.set_notice(&format!("Recovery copies could not be listed: {error}")),
            Finished::Write { slot, version, result } => {
                if self.recovery.slot_path.as_deref() != Some(slot.path()) {
                    purge(slot);
                    return;
                }
                self.recovery.slot = Some(slot);
                match result {
                    Ok(()) => self.recovery.saved_version = version,
                    Err(error) => self.set_notice(&format!("Recovery copy could not be written: {error}")),
                }
            }
            Finished::Read { record, result } => match result {
                Ok((lock, recovered)) if !self.session().is_dirty() => {
                    let name = record.info.as_ref().map_or("Drawing", |info| info.title.as_str());
                    match self.session.accept_recovery(recovered, name) {
                        Ok(()) => {
                            self.began_opened_drawing(&serde_json::json!({}), None);
                            self.recovery.opened_record = Some((record, lock));
                            self.recovery.offers_open = false;
                            self.set_notice("Recovered drawing. Use Save As to give it a file.");
                        }
                        Err(error) => self.recovery.error = Some(error.to_string()),
                    }
                }
                Ok(_) => self.recovery.error = Some("Save or close the drawing on view before opening a recovery copy.".to_owned()),
                Err(error) => self.recovery.error = Some(error),
            },
            Finished::Discard { path, result } => match result {
                Ok(()) => {
                    self.recovery.records.retain(|record| record.drawing != path);
                    self.recovery.offers_open = !self.recovery.records.is_empty();
                }
                Err(error) => self.recovery.error = Some(error),
            },
        }
    }

    pub(crate) fn recovery_dialog(&mut self, ctx: &Context, t: Tokens) {
        if !self.recovery.offers_open {
            return;
        }
        let Some(root) = self.recovery.root.clone() else { return };
        let busy = self.recovery.worker.is_some();
        let dirty = self.session().is_dirty();
        let mut selected = None;
        let mut later = false;
        let modal = egui::Modal::new(Id::unique("recovery_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.heading("Recover drawings");
            if dirty {
                ui.label("Save the drawing on view before opening another recovery copy.");
            }
            egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                for (index, record) in self.recovery.records.iter().enumerate() {
                    ui.push_id(index, |ui| {
                        if let Some(info) = &record.info {
                            ui.label(&info.title);
                            ui.label(format!("{} — {}", info.original.as_deref().unwrap_or("Never saved"), info.saved));
                        } else {
                            ui.label("Recovery details unreadable");
                        }
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(!busy && !dirty && record.bytes <= diacraft_engine::recovery::MAX_BYTES, egui::Button::new("Open"))
                                .clicked()
                            {
                                selected = Some((index, false));
                            }
                            if ui.add_enabled(!busy, egui::Button::new("Discard")).clicked() {
                                selected = Some((index, true));
                            }
                        });
                    });
                    ui.separator();
                }
            });
            if let Some(error) = &self.recovery.error {
                ui.label(error);
            }
            later = ui.button("Later").clicked();
        });
        if later || modal.should_close() {
            self.recovery.offers_open = false;
            return;
        }
        if let Some((index, discard)) = selected
            && let Some(record) = self.recovery.records.get(index).cloned()
        {
            self.recovery.error = None;
            self.recovery_work(ctx, move || {
                if discard {
                    let result = store::discard(&root, &record).map_err(|why| why.to_string());
                    Finished::Discard { path: record.drawing, result }
                } else {
                    let result = diacraft_engine::guard::catch_panic(|| {
                        let lock = store::lease(&root, &record).map_err(|why| why.to_string())?;
                        let drawing = diacraft_engine::recovery::read(&record.drawing)?;
                        Ok((lock, drawing))
                    })
                    .unwrap_or_else(|why| Err(why));
                    Finished::Read { record, result }
                }
            });
        }
    }
}

fn purge(slot: Slot) {
    cleanup(move || slot.purge());
}

fn cleanup(work: impl FnOnce() -> std::io::Result<()> + Send + 'static) {
    // The marker is already durable. A later startup can clean up if this job is interrupted.
    if let Err(why) = std::thread::Builder::new().name("diacraft-recovery-cleanup".to_owned()).spawn(move || {
        if let Err(why) = work() {
            log::warn!("recovery cleanup deferred: {why}");
        }
    }) {
        log::warn!("recovery cleanup worker could not start: {why}");
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
    use diacraft_engine::Session;
    use serde_json::json;
    use std::sync::Arc;

    fn finish(app: &mut DiacraftApp) {
        let receive = app.recovery.worker.take().unwrap();
        let result = receive.recv_timeout(Duration::from_secs(30)).unwrap();
        app.recovery_finished(result);
    }

    #[test]
    fn recovery_waits_for_the_interval_and_save_retires_the_copy() {
        let root = tempfile::tempdir().unwrap();
        let clock = crate::clock::Clock::manual();
        let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
        let mut app =
            DiacraftApp::new(Session::isolated(), None).with_prefs(prefs).with_clock(clock.clone()).with_recovery(root.path().to_path_buf());
        let ctx = Context::default();
        app.advance_recovery(&ctx);
        finish(&mut app);
        app.execute("file.new", &json!({})).unwrap();
        clock.advance(Duration::from_secs(600));
        app.advance_recovery(&ctx);
        assert!(app.recovery.slot.is_none() && app.recovery.worker.is_none());
        app.execute("shape.drop", &json!({"page":1,"master":"rectangle","x":2,"y":2})).unwrap();
        app.advance_recovery(&ctx);
        clock.advance(Duration::from_secs(599));
        app.advance_recovery(&ctx);
        assert!(app.recovery.worker.is_none());
        clock.advance(Duration::from_secs(1));
        app.advance_recovery(&ctx);
        finish(&mut app);
        let path = app.recovery.slot.as_ref().unwrap().path().join("drawing.diacraft");
        assert!(path.is_file());
        let own = root.path().join("saved.diacraft");
        app.execute("file.save_as", &json!({"path":own})).unwrap();
        assert!(app.recovery.slot_path.is_none());
        assert!(store::list(root.path()).unwrap().is_empty());
    }

    #[test]
    fn the_options_interval_persists_in_the_profile() {
        let host = Arc::new(MemoryHost::default());
        let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
        let mut app = DiacraftApp::new(Session::isolated(), None).with_prefs(profile);
        app.execute("window.recoveryInterval", &json!({"minutes":0})).unwrap();
        app.flush_prefs();
        let (reopened, _) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
        assert_eq!(reopened.get().interface.recovery_minutes, 0);
    }
}
