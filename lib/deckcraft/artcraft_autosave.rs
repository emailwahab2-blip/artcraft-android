//! AutoSave ala WordCraft (tambalan ArtcraftAndroid, lib/deckcraft_autosave.sh).
//!
//! Sakelar "AutoSave" di title bar. Bila menyala dan presentasi aktif sudah punya file
//! (.pptx / .deckcraft, dibuka atau disimpan), setiap perubahan ditulis ke file itu otomatis:
//! paling cepat 2,5 detik setelah simpan otomatis terakhir dan 1,5 detik setelah sentuhan /
//! ketikan terakhir — sama dengan `WordApp::autosave_tick`. Gagal simpan → AutoSave dimatikan
//! untuk file itu sampai disimpan manual lagi. Pilihan nyala/mati disimpan di `autosave.txt`
//! di folder setelan.

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use egui::{Sense, Stroke, Ui, pos2, vec2};

use super::{SlideApp, json, monotonic_secs, theme};

const FILE: &str = "autosave.txt";

static ON: AtomicBool = AtomicBool::new(true);

#[derive(Default)]
struct Clock {
    last_save: f64,
    last_input: f64,
    /// File yang AutoSave-nya gagal; dilewati sampai disimpan manual (tak kotor lagi).
    failed: Option<String>,
}

static CLOCK: Mutex<Clock> = Mutex::new(Clock { last_save: 0.0, last_input: 0.0, failed: None });

fn clock() -> std::sync::MutexGuard<'static, Clock> {
    CLOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(crate) fn load(dir: &Path) {
    if let Ok(s) = std::fs::read_to_string(dir.join(FILE)) {
        ON.store(s.trim() != "0", Ordering::Relaxed);
    }
}

pub(crate) fn save(dir: &Path) {
    let _ = std::fs::write(dir.join(FILE), if ON.load(Ordering::Relaxed) { "1" } else { "0" });
}

/// Format yang menyimpan semuanya (format lain, mis. .ppt/.odp/.pdf, tak ditimpa diam-diam).
fn keeps_everything(path: &str) -> bool {
    let l = path.to_ascii_lowercase();
    l.ends_with(".pptx") || l.ends_with(".deckcraft")
}

enum Block {
    NoDoc,
    Unsaved,
    Format(String),
    Failed,
}

impl Block {
    fn reason(&self) -> String {
        match self {
            Block::NoDoc => "No presentation is open".into(),
            Block::Unsaved => "Save the presentation first to turn on AutoSave".into(),
            Block::Format(name) => format!("AutoSave works only with .pptx and .deckcraft files ({name} is not)"),
            Block::Failed => "AutoSave failed; save the presentation to turn it back on".into(),
        }
    }
}

impl SlideApp {
    fn artcraft_autosave_block(&self) -> Option<Block> {
        if self.services.host_save.is_some() {
            return Some(Block::Unsaved);
        }
        let Some(d) = self.session.active() else { return Some(Block::NoDoc) };
        let Some(path) = d.path.as_deref() else { return Some(Block::Unsaved) };
        if !keeps_everything(path) {
            let name = Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            return Some(Block::Format(name));
        }
        let mut c = clock();
        if c.failed.as_deref() == Some(path) {
            if d.is_dirty() {
                return Some(Block::Failed);
            }
            c.failed = None;
        }
        None
    }

    /// Dipanggil tiap `logic` (dari `autosave_if_due`).
    pub(super) fn artcraft_autosave_tick(&mut self, ctx: &egui::Context) {
        let now = monotonic_secs();
        let busy = ctx.input(|i| !i.events.is_empty() || i.pointer.any_down());
        if busy {
            clock().last_input = now;
        }
        if !ON.load(Ordering::Relaxed) || !self.session.active().is_some_and(|d| d.is_dirty()) {
            return;
        }
        if self.artcraft_autosave_block().is_some() {
            return;
        }
        let (last_save, last_input) = {
            let c = clock();
            (c.last_save, c.last_input)
        };
        if now - last_save > 2.5 && now - last_input > 1.5 {
            clock().last_save = now;
            if let Err(e) = self.session.execute("file.save", &json!({})) {
                log::warn!("AutoSave failed: {e}");
                clock().failed = self.session.active().and_then(|d| d.path.clone());
                self.set_status(format!("AutoSave failed: {e}. Save the presentation to turn AutoSave back on."));
            }
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
    }

    /// Sakelar AutoSave di title bar (tampilan meniru WordCraft).
    pub(crate) fn artcraft_autosave_switch(&mut self, ui: &mut Ui) {
        let t = theme::Tokens::get(ui.ctx());
        let block = self.artcraft_autosave_block();
        let on = ON.load(Ordering::Relaxed) && block.is_none();
        let color = if block.is_some() { t.text_dim.gamma_multiply(0.6) } else { t.text_dim };
        let text = ui.add(egui::Label::new(egui::RichText::new("AutoSave").font(theme::font(11.5)).color(color)).selectable(false).sense(Sense::click()));
        let (r, resp) = ui.allocate_exact_size(vec2(30.0, 16.0), Sense::click());
        let (fill, stroke, knob_fill) = match (&block, on) {
            (Some(_), _) => (t.control.gamma_multiply(0.5), t.border.gamma_multiply(0.7), t.text_dim.gamma_multiply(0.45)),
            (None, true) => (t.accent, t.accent, t.accent_text),
            (None, false) => (t.control, t.border, t.text_dim),
        };
        ui.painter().rect(r, 8.0, fill, Stroke::new(1.0, stroke), egui::StrokeKind::Inside);
        let knob = if on { r.max.x - 8.0 } else { r.min.x + 8.0 };
        ui.painter().circle_filled(pos2(knob, r.center().y), 5.0, knob_fill);
        let tip = block.as_ref().map_or_else(|| "AutoSave saves every change to the file (needs a saved presentation)".to_string(), Block::reason);
        let text = text.on_hover_text(tip.as_str());
        let resp = resp.on_hover_text(tip.as_str());
        if text.clicked() || resp.clicked() {
            match block {
                None => {
                    let now = !ON.load(Ordering::Relaxed);
                    ON.store(now, Ordering::Relaxed);
                    self.set_status(if now { "AutoSave on" } else { "AutoSave off" });
                    if now {
                        clock().last_save = 0.0;
                    }
                }
                Some(Block::Unsaved) | Some(Block::Failed) if self.session.active().is_some() => {
                    ON.store(true, Ordering::Relaxed);
                    self.save();
                }
                Some(b) => self.set_status(b.reason()),
            }
        }
        ui.add_space(8.0);
    }
}
